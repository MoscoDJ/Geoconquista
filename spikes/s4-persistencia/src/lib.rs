//! Spike S4 de Geoconquista: ¿sobrevive una partida guardada en SQLite a que
//! el proceso muera en cualquier momento?
//!
//! El modelo es el de DEC-07 del plan de arranque:
//! - un **registro de eventos** de solo inserción (`events`),
//! - **instantáneas** periódicas del estado (`snapshots`),
//! - una tabla de **idempotencia** (`commands`): cada comando, identificado por
//!   su ID, se aplica como máximo una vez y su resultado queda guardado.
//!
//! Todo lo de un comando se escribe en **una sola transacción**, y solo después
//! de confirmarla se responde al cliente (AC-PERS-01).
//!
//! El "motor" es de juguete: transferencias de dinero y tiradas de dados. Basta
//! para probar la persistencia; las reglas de verdad llegan en E4.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Versiones que se guardan con cada partida (AC-PERS-02).
pub const RULES_VERSION: &str = "spike-reglas-1";
pub const CONTENT_VERSION: &str = "spike-contenido-1";

pub const PLAYERS: usize = 6;
/// Cada cuántos eventos se guarda una instantánea del estado.
pub const SNAPSHOT_EVERY: u64 = 50;

/// Error del spike. Para no añadir dependencias, todo error es un texto.
pub type Result<T> = std::result::Result<T, String>;

/// Convierte cualquier error que se pueda mostrar en nuestro `String`.
/// Se usa con `.map_err(e)` para poder usar `?` en todas partes.
pub fn e<E: std::fmt::Display>(err: E) -> String {
    err.to_string()
}

// ---------------------------------------------------------------------------
// Motor de juguete
// ---------------------------------------------------------------------------

/// Estado completo de la partida. En el juego real sería mucho más grande.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameState {
    /// Número de eventos aplicados. Sube de 1 en 1, sin huecos.
    pub version: u64,
    pub cash: [i64; PLAYERS],
    /// Suma de todos los dados tirados: detecta si una tirada se aplicó dos veces.
    pub dice_total: u64,
}

impl GameState {
    pub fn new() -> Self {
        GameState { version: 0, cash: [100; PLAYERS], dice_total: 0 }
    }

    /// Decide qué eventos produce un comando, **sin modificar el estado**.
    /// Si el comando no es válido, devuelve el motivo del rechazo.
    pub fn decide(&self, cmd: &Command, seed: u64) -> std::result::Result<Vec<Event>, String> {
        match *cmd {
            Command::Transfer { from, to, amount } => {
                if from >= PLAYERS || to >= PLAYERS || from == to || amount <= 0 {
                    return Err("transferencia inválida".into());
                }
                if self.cash[from] < amount {
                    return Err("saldo insuficiente".into());
                }
                Ok(vec![Event::Transferred { from, to, amount }])
            }
            Command::RollDice { player } => {
                if player >= PLAYERS {
                    return Err("jugador inválido".into());
                }
                // El dado depende solo de la semilla y de la versión: rehacer la
                // partida desde los eventos da exactamente los mismos dados.
                let mut rng = ChaCha8Rng::seed_from_u64(seed ^ (self.version + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                Ok(vec![Event::DiceRolled { player, d1: roll_d6(&mut rng), d2: roll_d6(&mut rng) }])
            }
        }
    }

    /// Aplica un evento ya decidido. Nunca falla: los eventos son hechos.
    pub fn apply(&mut self, ev: &Event) {
        match *ev {
            Event::Transferred { from, to, amount } => {
                self.cash[from] -= amount;
                self.cash[to] += amount;
            }
            Event::DiceRolled { d1, d2, .. } => {
                self.dice_total += u64::from(d1) + u64::from(d2);
            }
        }
        self.version += 1;
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

/// Un dado de 6 caras sin sesgo: descarta los valores que harían que unas caras
/// salieran un poco más que otras (muestreo por rechazo).
fn roll_d6(rng: &mut ChaCha8Rng) -> u8 {
    let limit = u32::MAX - (u32::MAX % 6);
    loop {
        let x = rng.next_u32();
        if x < limit {
            return (x % 6) as u8 + 1;
        }
    }
}

/// Lo que pide un cliente.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "tipo")]
pub enum Command {
    Transfer { from: usize, to: usize, amount: i64 },
    RollDice { player: usize },
}

/// Lo que pasó. Es lo único que se guarda en el registro de eventos.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "tipo")]
pub enum Event {
    Transferred { from: usize, to: usize, amount: i64 },
    DiceRolled { player: usize, d1: u8, d2: u8 },
}

/// Respuesta a un comando. Se guarda para devolver la misma si se reintenta.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "resultado")]
pub enum Outcome {
    Applied { version: u64 },
    Rejected { reason: String },
}

// ---------------------------------------------------------------------------
// Persistencia
// ---------------------------------------------------------------------------

/// Modo de sincronización de SQLite. `Full` espera a que el disco confirme
/// cada transacción; `Normal` puede perder las últimas ante un corte de luz;
/// `Off` no espera nunca al disco. `Off` solo sirve de control en las pruebas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncMode {
    Full,
    Normal,
    Off,
}

impl SyncMode {
    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "full" => Ok(SyncMode::Full),
            "normal" => Ok(SyncMode::Normal),
            "off" => Ok(SyncMode::Off),
            other => Err(format!("modo desconocido: {other} (usa full, normal u off)")),
        }
    }
    fn pragma(self) -> &'static str {
        match self {
            SyncMode::Full => "FULL",
            SyncMode::Normal => "NORMAL",
            SyncMode::Off => "OFF",
        }
    }
}

/// Respuesta de `Store::handle`: el resultado y si era un reintento.
#[derive(Debug, Clone)]
pub struct Handled {
    pub outcome: Outcome,
    /// `true` si el comando ya estaba guardado y no se volvió a aplicar.
    pub duplicate: bool,
}

/// Una partida abierta: la conexión a SQLite y el estado en memoria.
pub struct Store {
    conn: Connection,
    game_id: String,
    seed: u64,
    state: GameState,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS games (
    game_id         TEXT PRIMARY KEY,
    rules_version   TEXT NOT NULL,
    content_version TEXT NOT NULL,
    seed            INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS events (
    game_id    TEXT NOT NULL,
    version    INTEGER NOT NULL,
    command_id TEXT NOT NULL,
    payload    TEXT NOT NULL,
    PRIMARY KEY (game_id, version)
);
CREATE TABLE IF NOT EXISTS commands (
    game_id    TEXT NOT NULL,
    command_id TEXT NOT NULL,
    result     TEXT NOT NULL,
    PRIMARY KEY (game_id, command_id)
);
CREATE TABLE IF NOT EXISTS snapshots (
    game_id TEXT NOT NULL,
    version INTEGER NOT NULL,
    state   TEXT NOT NULL,
    PRIMARY KEY (game_id, version)
);
";

/// Abre la base de datos con la configuración que se está probando.
pub fn connect(path: &Path, mode: SyncMode) -> Result<Connection> {
    let conn = Connection::open(path).map_err(e)?;
    // WAL: los lectores no bloquean al escritor y la recuperación es robusta.
    conn.pragma_update(None, "journal_mode", "WAL").map_err(e)?;
    conn.pragma_update(None, "synchronous", mode.pragma()).map_err(e)?;
    conn.execute_batch(SCHEMA).map_err(e)?;
    Ok(conn)
}

impl Store {
    /// Abre (o crea) una partida y reconstruye su estado.
    /// Rechaza la partida si se guardó con otras versiones de reglas o contenido (AC-PERS-02).
    pub fn open(path: &Path, mode: SyncMode, game_id: &str, rules_version: &str) -> Result<Self> {
        let conn = connect(path, mode)?;
        let found: Option<(String, String, i64)> = conn
            .query_row(
                "SELECT rules_version, content_version, seed FROM games WHERE game_id = ?1",
                params![game_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(e)?;
        let seed = match found {
            Some((rules, content, seed)) => {
                if rules != rules_version || content != CONTENT_VERSION {
                    return Err(format!(
                        "la partida {game_id} se guardó con reglas «{rules}» y contenido «{content}», \
                         pero este programa usa reglas «{rules_version}» y contenido «{CONTENT_VERSION}»"
                    ));
                }
                seed as u64
            }
            None => {
                let seed: u64 = 0x5EED_0000_0000_0042;
                conn.execute(
                    "INSERT INTO games VALUES (?1, ?2, ?3, ?4)",
                    params![game_id, rules_version, CONTENT_VERSION, seed as i64],
                )
                .map_err(e)?;
                seed
            }
        };
        let state = recover(&conn, game_id)?;
        Ok(Store { conn, game_id: game_id.to_string(), seed, state })
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Procesa un comando. Todo se escribe en una sola transacción y el estado
    /// en memoria solo cambia **después** de confirmarla.
    pub fn handle(&mut self, command_id: &str, cmd: &Command) -> Result<Handled> {
        // IMMEDIATE: toma el bloqueo de escritura desde el principio.
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(e)?;

        // 1. ¿Ya se procesó este comando? Entonces se devuelve lo mismo que la primera vez.
        let previous: Option<String> = tx
            .query_row(
                "SELECT result FROM commands WHERE game_id = ?1 AND command_id = ?2",
                params![self.game_id, command_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(e)?;
        if let Some(result) = previous {
            tx.commit().map_err(e)?;
            return Ok(Handled { outcome: serde_json::from_str(&result).map_err(e)?, duplicate: true });
        }

        // 2. Decidir y aplicar sobre una copia del estado.
        let mut next = self.state.clone();
        let outcome = match next.decide(cmd, self.seed) {
            Ok(events) => {
                for ev in &events {
                    next.apply(ev);
                    tx.execute(
                        "INSERT INTO events VALUES (?1, ?2, ?3, ?4)",
                        params![self.game_id, next.version as i64, command_id, serde_json::to_string(ev).map_err(e)?],
                    )
                    .map_err(e)?;
                    if next.version.is_multiple_of(SNAPSHOT_EVERY) {
                        tx.execute(
                            "INSERT INTO snapshots VALUES (?1, ?2, ?3)",
                            params![self.game_id, next.version as i64, serde_json::to_string(&next).map_err(e)?],
                        )
                        .map_err(e)?;
                    }
                }
                Outcome::Applied { version: next.version }
            }
            Err(reason) => Outcome::Rejected { reason },
        };

        // 3. Guardar el resultado para la idempotencia y confirmar.
        tx.execute(
            "INSERT INTO commands VALUES (?1, ?2, ?3)",
            params![self.game_id, command_id, serde_json::to_string(&outcome).map_err(e)?],
        )
        .map_err(e)?;
        tx.commit().map_err(e)?;

        // 4. Solo ahora cambia el estado en memoria.
        self.state = next;
        Ok(Handled { outcome, duplicate: false })
    }
}

/// Reconstruye el estado: la última instantánea más los eventos posteriores.
pub fn recover(conn: &Connection, game_id: &str) -> Result<GameState> {
    let snapshot: Option<String> = conn
        .query_row(
            "SELECT state FROM snapshots WHERE game_id = ?1 ORDER BY version DESC LIMIT 1",
            params![game_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(e)?;
    let mut state = match snapshot {
        Some(json) => serde_json::from_str(&json).map_err(e)?,
        None => GameState::new(),
    };
    replay_after(conn, game_id, &mut state)?;
    Ok(state)
}

/// Aplica en orden todos los eventos con versión mayor que la del estado.
fn replay_after(conn: &Connection, game_id: &str, state: &mut GameState) -> Result<()> {
    let mut stmt = conn
        .prepare("SELECT version, payload FROM events WHERE game_id = ?1 AND version > ?2 ORDER BY version")
        .map_err(e)?;
    let rows = stmt
        .query_map(params![game_id, state.version as i64], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(e)?;
    for row in rows {
        let (version, payload) = row.map_err(e)?;
        if version as u64 != state.version + 1 {
            return Err(format!("hueco en el registro: se esperaba la versión {}, hay {version}", state.version + 1));
        }
        state.apply(&serde_json::from_str(&payload).map_err(e)?);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Verificación
// ---------------------------------------------------------------------------

/// Resultado de revisar una base de datos después de una caída.
#[derive(Debug)]
pub struct Report {
    pub integrity: String,
    pub events: u64,
    pub commands: u64,
    pub snapshots: u64,
    /// Comandos con más de un evento asociado (debe ser 0: nada se aplicó dos veces).
    pub duplicated_commands: u64,
    /// El estado rehecho desde cero coincide con el de instantánea + eventos.
    pub replay_matches: bool,
    /// Cada instantánea coincide con el estado rehecho hasta su versión.
    pub snapshots_match: bool,
    pub final_state: GameState,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.integrity == "ok" && self.duplicated_commands == 0 && self.replay_matches && self.snapshots_match
    }
}

/// Revisa la base de datos a fondo. Abre su propia conexión.
pub fn verify(path: &Path, game_id: &str) -> Result<Report> {
    let conn = connect(path, SyncMode::Full)?;
    let integrity: String = conn.query_row("PRAGMA integrity_check", [], |r| r.get(0)).map_err(e)?;
    let count = |sql: &str| -> Result<u64> {
        conn.query_row(sql, params![game_id], |r| r.get::<_, i64>(0)).map(|n| n as u64).map_err(e)
    };
    let events = count("SELECT COUNT(*) FROM events WHERE game_id = ?1")?;
    let commands = count("SELECT COUNT(*) FROM commands WHERE game_id = ?1")?;
    let snapshots = count("SELECT COUNT(*) FROM snapshots WHERE game_id = ?1")?;
    let duplicated_commands = count(
        "SELECT COUNT(*) FROM (SELECT command_id FROM events WHERE game_id = ?1 GROUP BY command_id HAVING COUNT(*) > 1)",
    )?;

    // Rehacer desde cero, comprobando cada instantánea por el camino.
    let mut snaps: std::collections::HashMap<u64, GameState> = std::collections::HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT version, state FROM snapshots WHERE game_id = ?1").map_err(e)?;
        let rows = stmt
            .query_map(params![game_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .map_err(e)?;
        for row in rows {
            let (v, json) = row.map_err(e)?;
            snaps.insert(v as u64, serde_json::from_str(&json).map_err(e)?);
        }
    }
    let mut full = GameState::new();
    let mut snapshots_match = true;
    {
        let mut stmt = conn.prepare("SELECT payload FROM events WHERE game_id = ?1 ORDER BY version").map_err(e)?;
        let rows = stmt.query_map(params![game_id], |r| r.get::<_, String>(0)).map_err(e)?;
        for row in rows {
            full.apply(&serde_json::from_str(&row.map_err(e)?).map_err(e)?);
            if let Some(s) = snaps.get(&full.version) {
                snapshots_match &= *s == full;
            }
        }
    }
    let recovered = recover(&conn, game_id)?;
    Ok(Report {
        integrity,
        events,
        commands,
        snapshots,
        duplicated_commands,
        replay_matches: recovered == full,
        snapshots_match,
        final_state: full,
    })
}

/// Todos los IDs de comando guardados.
pub fn command_ids(path: &Path, game_id: &str) -> Result<std::collections::HashSet<String>> {
    let conn = connect(path, SyncMode::Full)?;
    let mut stmt = conn.prepare("SELECT command_id FROM commands WHERE game_id = ?1").map_err(e)?;
    let rows = stmt.query_map(params![game_id], |r| r.get::<_, String>(0)).map_err(e)?;
    rows.collect::<std::result::Result<_, _>>().map_err(e)
}

/// ¿Está guardado este comando?
pub fn has_command(path: &Path, game_id: &str, command_id: &str) -> Result<bool> {
    let conn = connect(path, SyncMode::Full)?;
    conn.query_row(
        "SELECT 1 FROM commands WHERE game_id = ?1 AND command_id = ?2",
        params![game_id, command_id],
        |_| Ok(()),
    )
    .optional()
    .map(|o| o.is_some())
    .map_err(e)
}
