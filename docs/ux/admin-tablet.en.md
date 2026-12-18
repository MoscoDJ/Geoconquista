# Table console (tablet)

> This is the English translation of [admin-tablet.md](admin-tablet.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-018 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | Startup plan DEC-06; FS-001 §3 and §5; D-08, D-13 and D-22 (dice and roll for a player); FS-011 (roles); FS-014 §6 (host settings); S1 results (app, screen kept on) |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. What it is for

The tablet sits in the **center of the table**. It is where **the dice fall** and where the game is controlled from. Anyone can use it and it **sees no secrets**: it shows the same as the board, plus a few table controls (DEC-06). It never has commands of the “give money” kind.

## 2. During the game

```text
┌──────────────────────────────────────────────┐
│ ● Earthquake (Ana) · Dice            ⏸  ⚙︎   │
│                                              │
│                 ┌────┐  ┌────┐               │
│                 │ ⚂  │  │ ⚄  │   ← dice      │
│                 └────┘  └────┘     zone      │
│                                              │
│        Ana rolled 8 → Germany                │
│                                              │
│  [ Roll for Ana ]  (after 15 s with no roll) │
│  ──────────────────────────────────────────  │
│  Public minimap · latest event               │
└──────────────────────────────────────────────┘
```

| Element | What it does |
|---|---|
| **Dice zone** | Takes up almost the whole screen. The dice fall with their animation and sound when someone swipes on their phone; they end on the value the host decided (FS-001 §3). In a combat both dice fall, the attacker's and the defender's, labeled |
| **Turn and phase** | Who is playing and what comes next |
| **Roll for a player** | Appears when a player whose turn it is to roll has gone **15 s** without doing so. It stays in the public log as “rolled from the console” (D-22) |
| **Pause / resume** | Pauses the game for everyone |
| **Minimap and latest event** | The same public information as the board, in small |
| **Table notices** | Device change pending confirmation; disconnected player |

## 3. Confirming a device change

When someone claims their seat from another phone with their PIN (FS-011 §3), the console shows “Beto wants to join from another phone” with **Accept** or **Reject**. The previous device loses access on acceptance.

## 4. Outside the game

- **Lobby** (FS-016): pair, create a room, start, resume.
- **Host settings** (FS-014 §6): network mode, Wi-Fi networks, the Pi's own network, room language, audio volumes, backups and saved games. **Only outside a game in progress** (AC-011.7).

## 5. The app

- The app is only a wrapper around `/consola` (S1): it remembers the host's address, goes full screen and **keeps the screen on**.
- If it loses the connection, it shows “Reconnecting…” and comes back on its own (FS-012 §3).
- It works in landscape and in portrait; the dice zone adapts.

## 6. Acceptance criteria

- **AC-018.1:** the console neither receives nor shows anyone's cash, exact troops or cards (AC-011.2).
- **AC-018.2:** “Roll for a player” only appears after 15 s without rolling, only for the player whose turn it is to roll, and it stays in the public log.
- **AC-018.3:** the console's dice are the same as the board's and those the host decided.
- **AC-018.4:** the tablet's screen does not turn off while the app is open (checked in S1).
- **AC-018.5:** the host settings cannot be opened during a game in progress.

## 7. Questions for the creator

1. ~~15 s?~~ Yes (D-37).
2. ~~3D dice?~~ Yes, validating their smoothness on the tablet first (D-37).
