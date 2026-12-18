# Test strategy

> This is the English translation of [test-strategy.md](test-strategy.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | Startup plan §8 and CE-09; ADR-001; results of S1 and S4; FS-001 to FS-020 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. Principle

**Every implemented rule has its spec, its acceptance criterion and at least one passing test** (CE-09). The [acceptance matrix](acceptance-matrix.en.md) says which test covers each criterion. An example worked out in a document is an expectation, not a test, until it is run.

## 2. Levels

| Level | What it tests | Tool | When |
|---|---|---|---|
| **Engine: unit tests and scenarios** | Each rule with its examples from the documents (FS-001 to FS-008), written as cases with an initial state, commands, dice and an expected result | `cargo test` | E4 |
| **Engine: properties** | Invariants over thousands of random games: cash never negative, each country with a single owner, troops conserved in combat, determinism with a seed | `proptest` | E4 |
| **Privacy** | Views never contain other players' data (AC-011.1 to 011.3), and two histories with the same authorized data give the same views (AC-011.4) | `proptest` on the projections | E4 |
| **Content** | The FS-020 validator over all the data | `cargo test` and at startup | E4 |
| **Protocol and server** | Commands, idempotency, versions, reconnection, current connection, limits | Integration tests in Rust with simulated WebSocket clients (as in S1) | E5 |
| **Persistence** | Process kills at random moments, and recovery | The S4 torture harness, turned into a test | E5 |
| **Screens** | Components and their behavior with sample views | Vitest with Svelte Testing Library | E5 |
| **End-to-end** | A short game with several screens at once in real browsers | Playwright, without Internet | E5 |
| **Simulator** | Pace and balance: round of the first bloc, duration, seat advantage, variant A versus B | `tools/simulator` | E4 |
| **Real devices** | What S1 tested by hand: QR, reconnection, airplane mode, screen kept on, no Internet | Checklist, like the one from S1 | E5 and G2b |
| **Sessions with people** | Fun, duration, agency, phone use | [Session plan](playtest-plan.en.md) | E5 and E6 |

## 3. Continuous integration

On GitHub Actions, on every *pull request*:

1. `cargo fmt --check`, `cargo clippy` with no warnings, and `cargo test`.
2. A check that the TypeScript types generated from the protocol are up to date (AC-012.8).
3. Content validation (AC-020.1).
4. Type checking and tests of the screens (`svelte-check`, Vitest).
5. End-to-end tests with Playwright, with the network blocked except for the host (AC-014.1).
6. A check that every acceptance criterion of an `APROBADO` spec has its row in the matrix.

## 4. What cannot be automated

- **Power cut** on the Pi (AC-013.1): manual test at G2b, unplugging it with the harness running from another machine.
- **Readability at 2 m** (AC-017.1): with people, in front of the real TV.
- **Behavior of each phone** without Internet (AC-014.2): with real devices.

## 5. Test data

- Scenarios with a **fixed seed**: the same scenario always gives the same dice and the same result.
- Saved sample games, to test recovery and version compatibility.
- No real personal data in the tests.
