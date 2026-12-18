//! Protocolo del spike S1: los mensajes entre el servidor y las pantallas.
//!
//! Se definen **solo aquí**, en Rust. `ts-rs` genera sus tipos de TypeScript en
//! `web/src/generated/` al ejecutar `cargo test`. Si cambias un campo aquí y no
//! adaptas el cliente, el cliente deja de compilar (ADR-001, «tipos generados»).
//!
//! Los números van como `u32` o `f64`: `ts-rs` traduce `u64` a `bigint`, y el
//! JSON del navegador no lo entiende.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Qué pantalla es cada cliente.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Role {
    Tablero,
    Consola,
    Jugador,
}

/// Mensajes que envía una pantalla al servidor.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "tipo", rename_all = "snake_case")]
#[ts(export)]
pub enum ClientMsg {
    /// Primer mensaje tras conectar. `client_id` se guarda en el dispositivo,
    /// así que al reconectar el servidor reconoce al mismo cliente.
    Hello { client_id: String, role: Role, user_agent: String },
    /// Lanzar los dados (gesto de deslizar). `command_id` hace el comando idempotente.
    Roll { command_id: String },
    /// Latido: el servidor responde `Pong` con el mismo `t` para medir la latencia.
    Ping { t: f64 },
    /// Métricas de carga de la página, medidas en el navegador.
    Metrics { load_ms: f64, transfer_bytes: u32, rtt_ms: Option<f64> },
}

/// Una tirada de dados. La decide el servidor, nunca el cliente.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Roll {
    pub command_id: String,
    pub by: String,
    pub d1: u32,
    pub d2: u32,
}

/// Lo que el tablero muestra de cada dispositivo conectado.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClientInfo {
    pub client_id: String,
    pub role: Role,
    pub user_agent: String,
    pub connected: bool,
    pub connections: u32,
    pub load_ms: Option<f64>,
    pub transfer_bytes: Option<u32>,
    pub rtt_ms: Option<f64>,
}

/// Mensajes que envía el servidor.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "tipo", rename_all = "snake_case")]
#[ts(export)]
pub enum ServerMsg {
    /// Respuesta a `Hello`: el estado completo actual (al reconectar se pide todo, no un diff).
    Welcome { version: u32, last_roll: Option<Roll>, player_url: String },
    /// Hubo una tirada nueva, o se reenvía una repetida a quien la reintentó.
    Rolled { version: u32, roll: Roll, duplicate: bool },
    Pong { t: f64 },
    /// Lista de dispositivos, para el tablero.
    Presence { clients: Vec<ClientInfo> },
    /// El comando no se aceptó.
    Error { message: String },
}
