# System context and slice scope

> This is the English translation of [system-context.md](system-context.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-010 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | ADR-001 (approved, G2a); startup plan §6.3, DEC-05 and E5; D-13, D-28 to D-30, D-32 and D-34 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. What the system is

A single program, the **host**, runs on a Raspberry Pi 5 or on a laptop. It acts as referee and as server: it stores the game, applies the rules and serves the three screens over the local network. No function depends on the Internet.

```text
                       Local network (network mode: D-34)
 ┌──────────────────────────────────────────────────────────────────┐
 │ HOST: one Rust executable                                        │
 │  ├─ HTTP + WebSocket server (serves the embedded screens)        │
 │  ├─ pure rules engine: command → validation → events → state     │
 │  ├─ projections: state → public / console / player(i) view       │
 │  ├─ content: map, parameters, cards and texts (es/en)            │
 │  ├─ persistence: SQLite (events + snapshots + idempotency)       │
 │  └─ network: D-34 modes and host settings                        │
 │  Chromium in kiosk → http://127.0.0.1:<port>/tablero             │
 └────────────┬───────────────────────────┬─────────────────────────┘
       /consola (tablet, Android app)      /jugador (phones, by QR)
```

## 2. Surfaces

| Surface | Device | How it connects | What it sees |
|---|---|---|---|
| **Board** (`/tablero`) | TV connected to the host, in a browser in kiosk mode | `127.0.0.1`, on the host itself | Public view: map, track, dice, events and spectacle; the audio plays here |
| **Console** (`/consola`) | Tablet, inside the Android app (Capacitor) | Host IP, HTTP on the local network | Public view plus the table controls (pause, throw for a player) and the host settings. No secrets (DEC-06) |
| **Player** (`/jugador`) | Each player's phone, in the browser | QR on the board, HTTP on the local network | Public view plus their private data: cash, troops, cards and offers |

## 3. Components

Repository structure from ADR-001, created after G3:

| Component | Language | Responsibility | What it does not do |
|---|---|---|---|
| `packages/engine` | Rust | Rules FS-001 to FS-009: decides the events, applies them and computes the projections. Deterministic with a seed | Any I/O: no network, no disk, no clock, no unseeded randomness |
| `packages/protocol` | Rust | Messages between the host and the screens (FS-012). Generates the TypeScript types | Logic |
| `packages/content` | Rust | Loads and validates the map, parameters, cards and texts | Rules |
| `apps/server` | Rust | HTTP and WebSocket, sessions, per-game command queue, persistence (FS-013), network (FS-014) | Decide rules: it delegates them to the engine |
| `apps/client` | TypeScript with Svelte 5 (D-35) | The three screens: draws views and sends commands. Texts per language (FS-009) | Decide rules, results or dice |
| `apps/console-android` | Capacitor | Packages `/consola`: asks for the host address and keeps the screen on | Be a second client: it shows the same `/consola` web |
| `tools/simulator` | Rust | Games with bots using the engine (E4) | — |
| `tools/viewer` | TypeScript | Development viewer: one person plays all the seats | Be a product surface |

## 4. Flow of a command

1. A screen sends a command with its ID, the version of the state it saw and the parameters (FS-012).
2. The server determines **who** sent it from the session, never from the content of the message (FS-011).
3. The **game queue** processes the commands one at a time.
4. The engine validates phase, turn, resources and target, and decides the events. If the command is not valid, it is rejected without changing anything.
5. Events, new version and command result are saved in **a single transaction** (FS-013).
6. The in-memory state is updated and each screen receives **its** filtered view and the events it can see.
7. Whoever sent the command receives the result.

## 5. Scope of the vertical slice (E5) — approved (D-36)

**In:**

- The approved v0 rules: turn, track (variant chosen by the simulator in E4), purchase, tariff, mortgage, emergency sale, bankruptcy, trade, blocs, recruitment, movement, combat, espionage, cards in hand, political asylum, victory by domination and by round limit.
- A single card: “The Leak”, in the Mail deck. The other special spaces have no effect (FS-002 §3).
- `familiar_u18` content, with all the texts in Spanish and English (FS-009).
- The three screens with their E3 UX and the art from the A1 kit.
- Saving, resuming and recovering from power cuts and connection drops.
- Network modes 1 (home network) and 3 (offline), and the host settings to choose them (FS-014).
- Host on a Linux laptop and on a Raspberry Pi 5 (G2b is required to close E5).

**Out** (E6 or later):

- Treaties, vassalage and victory by submission (`diplomacy.md`).
- The Tax Office, Immigration, Messaging and Truth or Dare decks, and the four +18 modes.
- Network mode 2 (hotspot with shared Internet).
- The full catalog of narrator voices.

## 6. Open decisions in this batch

1. ~~Interface framework~~ **Decided: Svelte 5** with TypeScript and Vite (D-35).
2. **Content format** (cards and texts): decided in `content/card-catalog-and-governance.md` (batch 3).

## 7. Acceptance criteria

- **AC-010.1:** `packages/engine` does not depend on any network, disk, thread or clock library; a build test checks this.
- **AC-010.2:** with the same seed, the same content and the same sequence of commands, the engine produces exactly the same events and the same state, on the server and in the simulator.
- **AC-010.3:** the host executable starts and serves the three screens without accessing the Internet (see FS-014).
