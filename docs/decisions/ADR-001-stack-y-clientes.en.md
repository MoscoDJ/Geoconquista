# ADR-001 — Technology and clients

> This is the English translation of [ADR-001-stack-y-clientes.md](ADR-001-stack-y-clientes.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| Status | **`APROBADO`**, with the evidence from S4, S1 and S3 |
| Date | 2026-12-17 |
| Origin | D-02 (QR without installing), D-03 (Android tablet), D-31 (Rust for server and engine); startup plan DEC-03 and DEC-04 |
| Approval | Creator, 2026-12-17 (G2a, D-33) |

## Context

What the technology has to meet:

- **Phones without installing anything:** players join by QR from the browser (D-02). The three screens (board, console and phone) are therefore web pages.
- **Tablet as an Android app** (D-03) that connects to the host over the local network and keeps the screen on.
- **No Internet:** everything is served from the host (`AGENTS.md` §6).
- **The host is in charge:** the server is the only authority and filters what each screen sees.
- **Reproducible games:** seeded random generator; same seed and same commands, same result (AC-001.1).
- **Games are never lost:** the state is saved durably after each command.
- **Modest host:** a Raspberry Pi 5 or a laptop.
- **Creator's priorities (D-31):** stability and execution speed. The creator also wants to practice Rust.

## Candidate decision

**Rust for the server, the engine, the protocol and the simulator. TypeScript for the three screens, which are web.**

| Piece | Candidate technology | Why |
|---|---|---|
| **Engine** (rules, no I/O) | Rust. Seeded ChaCha random generator. Property-based tests (`proptest`) | The compiler's types prevent mixing the public view with the private one and force every case of each phase to be handled. This is what best protects CE-04 (zero leaks) |
| **Protocol** | Rust types with `serde`, JSON over WebSocket, versioned. The TypeScript types are **generated** from Rust | One single definition of each message. If it changes in Rust and the client is not updated, the client does not compile |
| **Content** | Data files (map, parameters, cards and texts per language) validated on load | Figures and texts live in data (`AGENTS.md` §6, FS-009) |
| **Server** | Rust with `tokio` and `axum` (HTTP and WebSocket). The screens' files are **inside the executable** | One single file to host a game: download it and run it, with nothing else to install |
| **Persistence** | SQLite with `rusqlite`, bundled in the executable, in WAL mode with `synchronous=FULL` | Durable against crashes; validated in S4 |
| **Screens** (`/tablero`, `/consola`, `/jugador`) | TypeScript with Vite. The UI framework (React or Svelte) is chosen in E3 | The web ecosystem is the most mature for the art, animations, vector map and audio that art direction A calls for |
| **Tablet app** | Capacitor, wrapping the same `/consola` web | No second client to maintain; validated in S1 |
| **Simulator** | Rust program that uses the engine directly | Thousands of games with bots in seconds (E4) |
| **Development viewer** | The screens' web against a local server. Optional: the engine compiled to WebAssembly | Same engine everywhere, without rewriting rules |

**Distribution:** one executable per platform. 64-bit Linux and 64-bit ARM Linux (Raspberry Pi) are the target platforms; Windows and macOS are not promised until validated.

**Repository structure:** the one in the startup plan §6.3, with a Cargo workspace for the Rust pieces (`packages/engine`, `packages/protocol`, `packages/content`, `apps/server`, `tools/simulator`) and a pnpm workspace for the web ones (`apps/client`, `apps/console-android`, `tools/viewer`). It is created only after G3.

### What Rust speeds up and what it does not

- **Yes:** the server, the engine and the simulator, and startup and memory on the Pi.
- **No:** the smoothness of animations on the phones and on the board screen. That depends on the screens' web code and is measured in S1 (phones) and S2 (Pi).

## What the spikes must show to approve this ADR (G2a)

| Spike | Must show |
|---|---|
| **S4. Persistence** | With `rusqlite` in WAL and `synchronous=FULL`, killing the process (`kill -9`) before, during and after saving a command leaves neither a corrupted game nor a duplicated command. The save time per command is measured; the target is set from the data |
| **S1. Network and devices** | The Rust server serves the screens and the WebSocket to an old Android phone and an iPhone joining by QR. The phone's initial load fits the ≤ 5 MB target. Phones reconnect after being locked. The tablet's Capacitor app connects over unencrypted HTTP to the host's IP and keeps the screen on |
| **S3. No Internet** | Everything in S1 works with a router that has no Internet connection |
| **Generated types** | A change to a protocol message in Rust makes the TypeScript client fail to compile until it is updated |

## Evidence

### S4. Persistence (2026-12-17, “el cubo”: Linux x86_64, NVMe ext4)

Branch `spike/s4`, folder `spikes/s4-persistencia/`; the full report is in its `README.md`.

- **More than 1,900 `kill -9` kills** at random moments, including kills during recovery at startup. After each one: database intact, **no confirmed command lost**, **none applied twice**, and replaying the game from the events gives the same state as recovering from the latest snapshot.
- Commands that were saved just before dying, without getting to reply, were retried with the same ID and recognized as duplicates (CE-07, AC-PERS-01).
- A game saved with a different rules version is rejected with a clear message (AC-PERS-02).
- **Save time per command with `synchronous=FULL`:** median 5.7 ms, p99 of 10–11 ms, maximum 15.6 ms. With `NORMAL` it is about 100 times faster, but without a guarantee against power cuts.
- **Proposed target:** p99 save time per command ≤ 50 ms on the host's storage. The laptop meets it comfortably; the Pi is measured at G2b.
- **Limitation:** `OFF` mode, with no disk synchronization at all, also survives the `kill -9` kills, because the data is still in the operating system's cache. Killing the process does **not** prove durability against a power cut. That test, unplugging the Pi while the harness runs from another machine, is done at G2b (ADR-002).

**Conclusion:** SQLite with `rusqlite`, WAL and `synchronous=FULL`, one command per transaction and the reply after the commit, meets what S4 had to show on a laptop.

### S1 and S3. Local network and devices (2026-12-17, home network)

Branch `spike/s1`, folder `spikes/s1-red/`; the full report is in its `README.md`. Devices: Pixel 11 Pro XL, iPhone 17 Pro Max and Xiaomi Pad 7 (Android 16, HyperOS 3).

- **Rust server** of 3.1 MB with the three screens inside; the web weighs 11 KB (5 KB compressed), far below the 5 MB target.
- **Phones by QR:** the Pixel and the iPhone open the player page, roll the dice by swiping, and the dice land on the tablet and on the board. Load in 16–61 ms and latency of 4–20 ms.
- **Reconnection:** after locking the phone, after airplane mode and after restarting the server, all three devices come back on their own. A roll made while offline is sent on reconnecting and applied **only once**.
- **Tablet:** the Capacitor app connects over unencrypted HTTP to the host's IP and **keeps the screen on** (checked with the system timeout at 15 s and with a control test).
- **Generated types:** a change to a message in Rust made the client fail to compile until it was updated.
- **No Internet (S3):** the web contains no external URL and loads with the network blocked except for the host. The iPhone and the tablet worked with the router's Internet cable unplugged. **The Pixel did not:** Android switches to mobile data when the Wi-Fi has no Internet and stops reaching the host.

**Conclusion:** the technology meets S1. S3 is met as far as the game is concerned (nothing goes out to the Internet), but the no-Internet mode must handle Android's behavior. It is resolved with the three network modes of D-34: in “offline” mode, the Pi creates its network and answers Android's and iOS's connectivity checks (tested at G2b, ADR-002). With Internet on the Wi-Fi, the normal case at home, there is no problem.

**Findings for E3:** each device's state must depend on its current connection (an old connection that expires does not disconnect it); the host's firewall must be covered in the installation; command IDs cannot use `crypto.randomUUID` over HTTP.

## Alternatives considered

- **TypeScript everywhere** (startup plan recommendation DEC-04): one language, faster iteration and more potential contributors. It is viable; it is set aside because of the creator's priority on stability and speed (D-31).
- **Rust everywhere, with the UI in WebAssembly** (Leptos, Dioxus or Yew): one language, but the animation and art ecosystem is much less mature and would hold back the visual quality.
- **Tauri 2 instead of Capacitor for the tablet:** reconsidered if Capacitor does not pass S1.
- **Flutter or Dart** (startup plan options A and B): set aside in the plan because of their CDN downloads and their weight in the phone's browser.

## Consequences

- **Positive:** one single executable for the host; many errors are caught at compile time; fast simulator; less memory on the Pi; Rust practice for the creator.
- **Negative:**
  - Two languages and a type-generation step between them.
  - Slower iteration while the v0 rules change (RK-14); mitigated by keeping figures in data.
  - Slower compilation than TypeScript.
  - Fewer contributors know Rust.

## Pending

- S4 on the Pi, with a power-cut test, and the Pi as an access point for the no-Internet mode: G2b (ADR-002).
- UI framework (React or Svelte) and content data format: in E3.
- Public screen on the Pi: ADR-002, with S2.
