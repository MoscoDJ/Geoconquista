# Persistence

> This is the English translation of [persistence.md](persistence.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-013 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | Startup plan DEC-07, CE-07 and §8.2; ADR-001 (approved) and S4 results |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. Model

The model that S4 validated:

- Append-only **event log**: everything that happened, in order.
- State **snapshots** every `instantanea_cada` = 50 events, for fast recovery.
- **Idempotency table**: the result of each command, by its ID (FS-012 §4).
- **Games:** each game stores its seed, the rules version and the content version, the game mode, the seats and its status (`en_curso`, `en_pausa`, `terminada`).

## 2. Database

- **SQLite** included in the executable (`rusqlite`), in **WAL** mode with **`synchronous=FULL`**.
- A single file for all the host's games, in the data folder (FS-015).
- Each accepted command saves its events, its result and the new version in **a single transaction**. Only after that is the response sent and the screens updated.
- A rejected command also saves its result, so that a retry receives the same response.

## 3. Recovery

- **On startup:** `PRAGMA integrity_check`. If it fails, the database is opened read-only and the board shows a warning; a damaged database is never overwritten.
- **On resuming a game:** the latest snapshot is loaded and the later events are applied. It is checked that there are no gaps in the versions.
- **Versions** (formerly AC-PERS-02): a game saved with other rules or other content is rejected with a clear message, unless a documented and approved migration exists.

## 4. Privacy

The seed, the order of the decks and the full log are `sistema` level (FS-011 §5): they are not sent to any screen. Whatever is exported for the public at the end (game history, statistics) is computed only from public events.

## 5. Backups and cleanup

- With WAL, copying the file while the host is writing can produce an inconsistent copy. Backups are made with SQLite's online backup API, from the host settings.
- Finished games are kept until the host operator deletes them.

## 6. What remains to be validated

- **Real power cut** on the Pi 5 with SSD: unplug it with the S4 harness running from another machine (G2b).
- **Save time on the Pi:** the target proposed in ADR-001 is a p99 ≤ 50 ms per command.

## 7. Acceptance criteria

- **AC-013.1** (formerly AC-PERS-01): after a power cut, every confirmed command is preserved, including the last one. A command in flight may or may not be saved; when it is retried with its ID, it is applied at most once. It is tested with failures before the commit, between the commit and the response, and after responding.
- **AC-013.2** (formerly AC-PERS-02): a game saved with other versions of the rules or the content is rejected with a clear message.
- **AC-013.3:** rebuilding a game from scratch with all its events gives the same state as recovering it from the latest snapshot.
- **AC-013.4:** a database that does not pass `integrity_check` is opened read-only and the board indicates it.
- **AC-013.5:** on the Pi 5 with SSD, the p99 save time per command is ≤ 50 ms.
