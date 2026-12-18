//! Spike S1 de Geoconquista: un servidor en Rust que sirve las tres pantallas
//! por la red local, con un QR para los móviles y un WebSocket con reconexión.
//!
//! Uso: `s1-red [puerto] [ip]`. Por defecto, puerto 8642 e IP detectada.

mod protocol;

use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{StatusCode, Uri, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use futures_util::{SinkExt, StreamExt};
use protocol::*;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use rust_embed::RustEmbed;
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

/// La web compilada (`web/dist`) queda dentro del ejecutable.
#[derive(RustEmbed)]
#[folder = "web/dist/"]
struct Assets;

/// Estado compartido de la «partida» del spike.
struct Game {
    version: u32,
    last_roll: Option<Roll>,
    /// Tiradas ya hechas, por ID de comando: un reintento no vuelve a tirar.
    rolls: HashMap<String, (u32, Roll)>,
    clients: HashMap<String, ClientInfo>,
    /// Conexión vigente de cada cliente. Al volver de modo avión, el móvil abre una
    /// conexión nueva mientras la vieja aún no ha caducado: cuando la vieja se cierre,
    /// no debe marcar al cliente como desconectado.
    active_conn: HashMap<String, u64>,
    rng: ChaCha8Rng,
}

struct Shared {
    game: Mutex<Game>,
    /// Canal de difusión: cada mensaje llega a todas las pantallas conectadas.
    tx: broadcast::Sender<ServerMsg>,
    player_url: String,
    /// Contador para numerar cada conexión WebSocket.
    next_conn: std::sync::atomic::AtomicU64,
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let port: u16 = args.get(1).and_then(|p| p.parse().ok()).unwrap_or(8642);
    let ip: IpAddr = args.get(2).and_then(|s| s.parse().ok()).unwrap_or_else(lan_ip);
    let player_url = format!("http://{ip}:{port}/jugador");

    let (tx, _) = broadcast::channel(64);
    let shared = Arc::new(Shared {
        game: Mutex::new(Game {
            version: 0,
            last_roll: None,
            rolls: HashMap::new(),
            clients: HashMap::new(),
            active_conn: HashMap::new(),
            rng: ChaCha8Rng::seed_from_u64(2026),
        }),
        tx,
        player_url: player_url.clone(),
        next_conn: std::sync::atomic::AtomicU64::new(1),
    });

    let app = Router::new()
        .route("/", get(|| async { Redirect::temporary("/tablero") }))
        .route("/ws", get(ws_handler))
        .route("/qr.svg", get(qr))
        .fallback(static_handler)
        .with_state(shared);

    // 0.0.0.0: escucha en todas las interfaces para que lleguen los móviles.
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await.expect("no se pudo abrir el puerto");
    println!("Geoconquista · spike S1");
    println!("  Tablero:  http://127.0.0.1:{port}/tablero");
    println!("  Consola:  http://{ip}:{port}/consola");
    println!("  Jugador:  {player_url}");
    axum::serve(listener, app).await.expect("el servidor se detuvo");
}

/// IP de la red local: la primera IPv4 privada que no sea de Docker ni de puentes virtuales.
fn lan_ip() -> IpAddr {
    let candidates = local_ip_address::list_afinet_netifas().unwrap_or_default();
    candidates
        .into_iter()
        .find(|(name, ip)| {
            let virtual_if = name.starts_with("docker") || name.starts_with("br-") || name.starts_with("veth") || name == "lo";
            matches!(ip, IpAddr::V4(v4) if v4.is_private()) && !virtual_if
        })
        .map(|(_, ip)| ip)
        .unwrap_or(IpAddr::from([127, 0, 0, 1]))
}

/// Sirve la web incrustada. Las rutas de las pantallas devuelven `index.html`.
async fn static_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = match path {
        "" | "tablero" | "consola" | "jugador" => "index.html",
        other => other,
    };
    match Assets::get(path) {
        Some(file) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            // Los archivos con hash en el nombre no cambian: se pueden guardar en caché.
            let cache = if path.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
            ([(header::CONTENT_TYPE, mime.as_ref().to_string()), (header::CACHE_CONTROL, cache.to_string())], file.data)
                .into_response()
        }
        None => (StatusCode::NOT_FOUND, "no encontrado").into_response(),
    }
}

/// QR con la dirección de la pantalla del jugador.
async fn qr(State(s): State<Arc<Shared>>) -> Response {
    let svg = qrcode::QrCode::new(s.player_url.as_bytes())
        .map(|code| {
            code.render::<qrcode::render::svg::Color>()
                .min_dimensions(320, 320)
                .dark_color(qrcode::render::svg::Color("#0f1c2e"))
                .light_color(qrcode::render::svg::Color("#f5ead2"))
                .build()
        })
        .unwrap_or_default();
    ([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response()
}

async fn ws_handler(ws: WebSocketUpgrade, State(s): State<Arc<Shared>>) -> Response {
    ws.on_upgrade(move |socket| client_loop(socket, s))
}

fn to_text(msg: &ServerMsg) -> Message {
    Message::Text(serde_json::to_string(msg).expect("serializable").into())
}

/// Vida de una conexión: espera `Hello`, envía el estado y luego atiende mensajes
/// del cliente y difusiones del servidor a la vez.
async fn client_loop(socket: WebSocket, s: Arc<Shared>) {
    let (mut sink, mut stream) = socket.split();
    let mut rx = s.tx.subscribe();
    let mut client_id: Option<String> = None;
    let conn = s.next_conn.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

    loop {
        tokio::select! {
            incoming = stream.next() => {
                let Some(Ok(msg)) = incoming else { break };
                let Message::Text(text) = msg else { continue };
                let Ok(msg) = serde_json::from_str::<ClientMsg>(text.as_str()) else {
                    let _ = sink.send(to_text(&ServerMsg::Error { message: "mensaje no válido".into() })).await;
                    continue;
                };
                let replies = handle(&s, &mut client_id, conn, msg);
                for r in replies {
                    if sink.send(to_text(&r)).await.is_err() { break; }
                }
            }
            outgoing = rx.recv() => {
                match outgoing {
                    Ok(msg) => { if sink.send(to_text(&msg)).await.is_err() { break; } }
                    // Si una pantalla va tan lenta que se pierde difusiones, se le reenvía el estado.
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        let welcome = welcome(&s);
                        if sink.send(to_text(&welcome)).await.is_err() { break; }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }

    // Desconexión: el cliente sigue en la lista, marcado como desconectado.
    if let Some(id) = client_id {
        let presence = {
            let mut g = s.game.lock().unwrap();
            // Solo cuenta si se cierra la conexión vigente; una vieja que caduca no cambia nada.
            if g.active_conn.get(&id) == Some(&conn) {
                log(&format!("ADIÓS   {}", short(&id)));
                if let Some(c) = g.clients.get_mut(&id) {
                    c.connected = false;
                }
                Some(presence(&g))
            } else {
                log(&format!("CADUCA  {} (conexión vieja; sigue conectado por otra)", short(&id)));
                None
            }
        };
        if let Some(p) = presence {
            let _ = s.tx.send(p);
        }
    }
}

fn welcome(s: &Shared) -> ServerMsg {
    let g = s.game.lock().unwrap();
    ServerMsg::Welcome { version: g.version, last_roll: g.last_roll.clone(), player_url: s.player_url.clone() }
}

fn presence(g: &Game) -> ServerMsg {
    let mut clients: Vec<ClientInfo> = g.clients.values().cloned().collect();
    clients.sort_by(|a, b| a.client_id.cmp(&b.client_id));
    ServerMsg::Presence { clients }
}

/// Procesa un mensaje. Devuelve las respuestas solo para este cliente; lo que
/// interesa a todos se difunde por el canal.
fn handle(s: &Shared, client_id: &mut Option<String>, conn: u64, msg: ClientMsg) -> Vec<ServerMsg> {
    match msg {
        ClientMsg::Hello { client_id: id, role, user_agent } => {
            log(&format!("HELLO   {} {:?} {}", short(&id), role, ua_short(&user_agent)));
            let presence = {
                let mut g = s.game.lock().unwrap();
                let entry = g.clients.entry(id.clone()).or_insert(ClientInfo {
                    client_id: id.clone(),
                    role,
                    user_agent: user_agent.clone(),
                    connected: true,
                    connections: 0,
                    load_ms: None,
                    transfer_bytes: None,
                    rtt_ms: None,
                });
                entry.connected = true;
                entry.connections += 1;
                entry.role = role;
                entry.user_agent = user_agent;
                g.active_conn.insert(id.clone(), conn);
                presence(&g)
            };
            *client_id = Some(id);
            let _ = s.tx.send(presence);
            vec![welcome(s)]
        }
        ClientMsg::Roll { command_id } => {
            let Some(id) = client_id.clone() else {
                return vec![ServerMsg::Error { message: "falta Hello".into() }];
            };
            let mut g = s.game.lock().unwrap();
            if g.clients.get(&id).map(|c| c.role) != Some(Role::Jugador) {
                return vec![ServerMsg::Error { message: "solo un jugador puede lanzar los dados".into() }];
            }
            // Idempotencia: si este comando ya se procesó, se devuelve la misma tirada solo a quien reintenta.
            if let Some((version, roll)) = g.rolls.get(&command_id) {
                log(&format!("ROLL    {} {} DUPLICADO (versión {version})", short(&id), short(&command_id)));
                return vec![ServerMsg::Rolled { version: *version, roll: roll.clone(), duplicate: true }];
            }
            let d1 = roll_d6(&mut g.rng);
            let d2 = roll_d6(&mut g.rng);
            g.version += 1;
            // Copiamos la versión: no se puede leer `g` mientras se modifica `g.rolls` con el mismo guardia.
            let version = g.version;
            let roll = Roll { command_id: command_id.clone(), by: short(&id), d1, d2 };
            g.rolls.insert(command_id, (version, roll.clone()));
            g.last_roll = Some(roll.clone());
            log(&format!("ROLL    {} {} -> {}+{} (versión {version})", short(&id), short(&roll.command_id), roll.d1, roll.d2));
            let _ = s.tx.send(ServerMsg::Rolled { version, roll, duplicate: false });
            vec![]
        }
        ClientMsg::Ping { t } => vec![ServerMsg::Pong { t }],
        ClientMsg::Metrics { load_ms, transfer_bytes, rtt_ms } => {
            let Some(id) = client_id.clone() else { return vec![] };
            let presence = {
                let mut g = s.game.lock().unwrap();
                if let Some(c) = g.clients.get_mut(&id) {
                    if load_ms > 0.0 {
                        c.load_ms = Some(load_ms);
                        c.transfer_bytes = Some(transfer_bytes);
                    }
                    if rtt_ms.is_some() {
                        c.rtt_ms = rtt_ms;
                    }
                }
                presence(&g)
            };
            let _ = s.tx.send(presence);
            vec![]
        }
    }
}

/// Registro con la hora, para seguir las pruebas con dispositivos reales.
fn log(msg: &str) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (h, m, s) = ((secs / 3600 + 18) % 24, secs / 60 % 60, secs % 60); // hora de México (UTC−6)
    println!("{h:02}:{m:02}:{s:02} {msg}");
}

fn ua_short(ua: &str) -> String {
    ua.split('(').nth(1).and_then(|r| r.split(')').next()).unwrap_or(ua).chars().take(40).collect()
}

/// Nombre corto y legible de un cliente para mostrarlo en pantalla.
fn short(id: &str) -> String {
    id.chars().take(6).collect()
}

/// Dado de 6 caras sin sesgo (muestreo por rechazo), como en S4.
fn roll_d6(rng: &mut ChaCha8Rng) -> u32 {
    let limit = u32::MAX - (u32::MAX % 6);
    loop {
        let x = rng.next_u32();
        if x < limit {
            return x % 6 + 1;
        }
    }
}
