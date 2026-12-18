//! Programa del spike S4. Subcomandos:
//!
//! - `writer <db> <modo>`: proceso que procesa comandos que le llegan por la
//!   entrada estándar y responde `ACK` cuando están guardados. Es la víctima.
//! - `torture <db> <modo> <iteraciones> <max_ms>`: arranca el `writer`, le manda
//!   comandos y lo mata con `kill -9` en un momento aleatorio; repite y comprueba.
//! - `bench <db> <modo> <n>`: mide cuánto tarda guardar cada comando.
//! - `version-check <db>`: comprueba que una partida de otra versión se rechaza.
//! - `verify <db>`: revisa una base de datos.

use s4_persistencia::*;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command as Proc, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

const GAME: &str = "partida-1";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let result = match args.get(1).map(String::as_str) {
        Some("writer") => writer(&args[2..]),
        Some("torture") => torture(&args[2..]),
        Some("bench") => bench(&args[2..]),
        Some("version-check") => version_check(&args[2..]),
        Some("verify") => verify_cmd(&args[2..]),
        _ => Err("uso: s4-persistencia <writer|torture|bench|version-check|verify> ...".into()),
    };
    if let Err(msg) = result {
        eprintln!("ERROR: {msg}");
        std::process::exit(1);
    }
}

fn arg<'a>(args: &'a [String], i: usize, name: &str) -> Result<&'a str> {
    args.get(i).map(String::as_str).ok_or_else(|| format!("falta el argumento <{name}>"))
}

/// Borra la base de datos y sus archivos auxiliares de WAL.
fn remove_db(db: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let mut p = db.as_os_str().to_owned();
        p.push(suffix);
        let _ = std::fs::remove_file(PathBuf::from(p));
    }
}

/// El comando número `i` de la secuencia. Siempre el mismo para el mismo `i`.
/// Mezcla tiradas, transferencias válidas y algunas que se rechazan por saldo.
fn command_for(i: u64) -> Command {
    if i.is_multiple_of(3) {
        Command::RollDice { player: (i % PLAYERS as u64) as usize }
    } else {
        let from = ((i / 3) % PLAYERS as u64) as usize;
        let to = (from + 1 + (i % 5) as usize) % PLAYERS;
        Command::Transfer { from, to, amount: 1 + (i % 5) as i64 }
    }
}

// ---------------------------------------------------------------------------
// writer: la víctima
// ---------------------------------------------------------------------------

fn writer(args: &[String]) -> Result<()> {
    let db = PathBuf::from(arg(args, 0, "db")?);
    let mode = SyncMode::parse(arg(args, 1, "modo")?)?;
    let mut store = Store::open(&db, mode, GAME, RULES_VERSION)?;
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    writeln!(out, "READY\t{}", store.state().version).map_err(e)?;
    out.flush().map_err(e)?;

    // Cada línea de entrada: <id>\t<comando en JSON>
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(e)?;
        let (id, json) = line.split_once('\t').ok_or("línea mal formada")?;
        let cmd: Command = serde_json::from_str(json).map_err(e)?;
        let handled = store.handle(id, &cmd)?;
        // El ACK sale solo después de confirmar la transacción.
        writeln!(
            out,
            "ACK\t{id}\t{}\t{}",
            u8::from(handled.duplicate),
            serde_json::to_string(&handled.outcome).map_err(e)?
        )
        .map_err(e)?;
        out.flush().map_err(e)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// torture: matar al writer una y otra vez
// ---------------------------------------------------------------------------

struct Victim {
    child: Child,
    lines: Receiver<String>,
}

fn spawn_writer(db: &Path, mode: &str) -> Result<Victim> {
    let exe = std::env::current_exe().map_err(e)?;
    let mut child = Proc::new(exe)
        .args(["writer", db.to_str().ok_or("ruta no válida")?, mode])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(e)?;
    // Un hilo lee la salida del writer y nos pasa cada línea por un canal.
    let stdout = child.stdout.take().ok_or("sin stdout")?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(std::result::Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    Ok(Victim { child, lines: rx })
}

/// Estadísticas de la tortura.
#[derive(Default)]
struct Stats {
    kills: u64,
    acked: u64,
    /// Comandos que llegaron a guardarse pero cuyo ACK se perdió con la muerte.
    persisted_without_ack: u64,
    /// Comandos en vuelo que no llegaron a guardarse.
    lost_in_flight: u64,
    /// Reintentos que el writer reconoció como ya aplicados.
    duplicates_detected: u64,
}

fn torture(args: &[String]) -> Result<()> {
    let db = PathBuf::from(arg(args, 0, "db")?);
    let mode = arg(args, 1, "modo")?.to_string();
    SyncMode::parse(&mode)?;
    let iterations: u64 = arg(args, 2, "iteraciones")?.parse().map_err(e)?;
    let max_ms: u64 = arg(args, 3, "max_ms")?.parse().map_err(e)?;
    remove_db(&db);

    let mut rng = ChaCha8Rng::seed_from_u64(2026);
    let mut stats = Stats::default();
    let mut outcomes: HashMap<String, Outcome> = HashMap::new(); // resultado confirmado de cada ID
    let mut next_i: u64 = 0; // siguiente comando nuevo de la secuencia
    let mut in_flight: Option<(String, Command)> = None; // enviado y sin ACK
    // Si el comando en vuelo quedó guardado sin ACK, el reintento debe detectarse como duplicado.
    let mut expect_duplicate = false;

    let started = Instant::now();
    for _ in 0..iterations {
        let mut v = spawn_writer(&db, &mode)?;
        let deadline = Instant::now() + Duration::from_micros(rng.next_u64() % (max_ms * 1000 + 1));
        let mut stdin = v.child.stdin.take().ok_or("sin stdin")?;

        'send: loop {
            let (id, cmd) = match in_flight.clone() {
                Some(pair) => pair,
                None => {
                    let pair = (format!("cmd-{next_i}"), command_for(next_i));
                    next_i += 1;
                    in_flight = Some(pair.clone());
                    pair
                }
            };
            let line = format!("{id}\t{}\n", serde_json::to_string(&cmd).map_err(e)?);
            if stdin.write_all(line.as_bytes()).and_then(|_| stdin.flush()).is_err() {
                break 'send; // el writer ya murió
            }
            // Esperar el ACK de este comando, o a que llegue la hora de matarlo.
            loop {
                let now = Instant::now();
                if now >= deadline {
                    break 'send;
                }
                match v.lines.recv_timeout(deadline - now) {
                    Ok(l) if l.starts_with("READY") => continue,
                    Ok(l) => {
                        record_ack(&l, &mut in_flight, &mut outcomes, &mut stats, &mut expect_duplicate)?;
                        if in_flight.is_none() {
                            continue 'send;
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => break 'send,
                    Err(RecvTimeoutError::Disconnected) => return Err("el writer murió solo".into()),
                }
            }
        }

        // kill -9 (SIGKILL): el proceso muere sin poder hacer nada.
        v.child.kill().map_err(e)?;
        v.child.wait().map_err(e)?;
        stats.kills += 1;
        // Los ACK que el writer escribió antes de morir siguen siendo válidos.
        while let Ok(l) = v.lines.recv_timeout(Duration::from_millis(20)) {
            if !l.starts_with("READY") {
                record_ack(&l, &mut in_flight, &mut outcomes, &mut stats, &mut expect_duplicate)?;
            }
        }

        // Comprobaciones después de cada muerte.
        let report = verify(&db, GAME)?;
        if !report.ok() {
            return Err(format!("base de datos incoherente tras la muerte {}: {report:?}", stats.kills));
        }
        let saved = command_ids(&db, GAME)?;
        if let Some(missing) = outcomes.keys().find(|id| !saved.contains(*id)) {
            return Err(format!("¡se perdió un comando confirmado! {missing}"));
        }
        if let Some((id, _)) = &in_flight {
            if saved.contains(id) {
                stats.persisted_without_ack += 1;
                expect_duplicate = true;
            } else {
                stats.lost_in_flight += 1;
                expect_duplicate = false;
            }
        }
    }

    // Ronda final sin matar: terminar el comando en vuelo y cerrar limpiamente.
    let mut v = spawn_writer(&db, &mode)?;
    {
        let mut stdin = v.child.stdin.take().ok_or("sin stdin")?;
        if let Some((id, cmd)) = &in_flight {
            writeln!(stdin, "{id}\t{}", serde_json::to_string(cmd).map_err(e)?).map_err(e)?;
        }
    } // cerrar stdin hace que el writer termine
    for l in v.lines.iter() {
        if !l.starts_with("READY") {
            record_ack(&l, &mut in_flight, &mut outcomes, &mut stats, &mut expect_duplicate)?;
        }
    }
    v.child.wait().map_err(e)?;

    // Comprobaciones finales.
    let report = verify(&db, GAME)?;
    let applied = outcomes.values().filter(|o| matches!(o, Outcome::Applied { .. })).count() as u64;
    let total_cash: i64 = report.final_state.cash.iter().sum();
    println!("Modo: {mode}");
    println!("Muertes con kill -9: {}", stats.kills);
    println!("Comandos confirmados (ACK): {}  · distintos: {}", stats.acked, outcomes.len());
    println!("Guardados pero sin ACK al morir: {}", stats.persisted_without_ack);
    println!("En vuelo y no guardados al morir: {}", stats.lost_in_flight);
    println!("Reintentos reconocidos como duplicados: {}", stats.duplicates_detected);
    println!("Comandos en la base: {}  · eventos: {}  · instantáneas: {}", report.commands, report.events, report.snapshots);
    println!("Comandos aplicados según los ACK: {applied}");
    println!("Integridad: {}  · rehacer = recuperar: {}  · instantáneas correctas: {}", report.integrity, report.replay_matches, report.snapshots_match);
    println!("Dinero total (debe ser {}): {total_cash}", 100 * PLAYERS as i64);
    println!("Tiempo: {:.1} s", started.elapsed().as_secs_f64());

    let fine = report.ok()
        && in_flight.is_none()
        && report.commands == outcomes.len() as u64
        && report.events == applied
        && total_cash == 100 * PLAYERS as i64;
    if fine {
        println!("RESULTADO: OK");
        Ok(())
    } else {
        Err("RESULTADO: FALLO en las comprobaciones finales".into())
    }
}

/// Procesa una línea `ACK` del writer y comprueba que corresponde al comando en vuelo.
fn record_ack(
    line: &str,
    in_flight: &mut Option<(String, Command)>,
    outcomes: &mut HashMap<String, Outcome>,
    stats: &mut Stats,
    expect_duplicate: &mut bool,
) -> Result<()> {
    let mut parts = line.splitn(4, '\t');
    let (Some("ACK"), Some(id), Some(dup), Some(json)) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return Err(format!("línea inesperada del writer: {line}"));
    };
    let Some((expected, _)) = in_flight.as_ref() else {
        return Err(format!("ACK sin comando en vuelo: {id}"));
    };
    if id != expected {
        return Err(format!("ACK de {id}, pero se esperaba {expected}"));
    }
    let duplicate = dup == "1";
    if duplicate != *expect_duplicate {
        return Err(format!("{id}: duplicado={duplicate}, se esperaba {expect_duplicate}"));
    }
    if duplicate {
        stats.duplicates_detected += 1;
    }
    outcomes.insert(id.to_string(), serde_json::from_str(json).map_err(e)?);
    stats.acked += 1;
    *in_flight = None;
    *expect_duplicate = false;
    Ok(())
}

// ---------------------------------------------------------------------------
// bench: cuánto tarda guardar un comando
// ---------------------------------------------------------------------------

fn bench(args: &[String]) -> Result<()> {
    let db = PathBuf::from(arg(args, 0, "db")?);
    let mode_name = arg(args, 1, "modo")?;
    let mode = SyncMode::parse(mode_name)?;
    let n: u64 = arg(args, 2, "n")?.parse().map_err(e)?;
    remove_db(&db);
    let mut store = Store::open(&db, mode, GAME, RULES_VERSION)?;
    let mut times: Vec<Duration> = Vec::with_capacity(n as usize);
    let started = Instant::now();
    for i in 0..n {
        let t = Instant::now();
        store.handle(&format!("cmd-{i}"), &command_for(i))?;
        times.push(t.elapsed());
    }
    let total = started.elapsed();
    times.sort();
    let pct = |p: f64| times[((times.len() as f64 - 1.0) * p).round() as usize].as_secs_f64() * 1000.0;
    println!(
        "{mode_name:>6}: n={n}  p50={:.3} ms  p95={:.3} ms  p99={:.3} ms  máx={:.3} ms  ({:.0} comandos/s)",
        pct(0.50),
        pct(0.95),
        pct(0.99),
        times.last().unwrap().as_secs_f64() * 1000.0,
        n as f64 / total.as_secs_f64()
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// version-check y verify
// ---------------------------------------------------------------------------

fn version_check(args: &[String]) -> Result<()> {
    let db = PathBuf::from(arg(args, 0, "db")?);
    remove_db(&db);
    {
        let mut store = Store::open(&db, SyncMode::Full, GAME, RULES_VERSION)?;
        store.handle("cmd-0", &command_for(0))?;
    }
    match Store::open(&db, SyncMode::Full, GAME, "spike-reglas-2") {
        Ok(_) => Err("se abrió una partida guardada con otra versión de reglas".into()),
        Err(msg) => {
            println!("Rechazo correcto (AC-PERS-02): {msg}");
            Ok(())
        }
    }
}

fn verify_cmd(args: &[String]) -> Result<()> {
    let db = PathBuf::from(arg(args, 0, "db")?);
    let report = verify(&db, GAME)?;
    println!("{report:#?}");
    if report.ok() { Ok(()) } else { Err("la verificación falló".into()) }
}
