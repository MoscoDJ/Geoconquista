# Public board

> This is the English translation of [public-display.md](public-display.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-017 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | Art direction A (D-11, D-16, D-19); audio direction (D-17, D-18, D-21, D-23); FS-001 to FS-008; FS-011 §6–§7 (public view and disclosures); startup plan AC-UX-02 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. What it is for

It is the screen the whole table watches: it says **whose turn it is, what is happening and who dominates the map**, and it provides the spectacle and the sound. It is read from **2 meters** away (AC-UX-02). It never shows private data (FS-011).

## 2. Layout (16:9)

```text
┌──────────────────────────────────────────────────────────────────────┐
│ ROUND 4/12      TURN: ● Earthquake (Ana) — Actions            ⏸ ⚠︎     │
│ ┌──────────────────────────────────────────────────────────────────┐ │
│ │ □ □ □ ▣ □ □ □ □ □ □ □ □   ← track (32 spaces) around it →        │ │
│ │ □                                                              □ │ │
│ │ □             STYLIZED MAP (D-16)                              □ │ │
│ │ □     owner colors and symbols, blocs, bands,                  □ │ │
│ │ □     mortgages, refugees                                      □ │ │
│ │ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ │ │
│ └──────────────────────────────────────────────────────────────────┘ │
│ ● Ana 6 countries · 2 blocs · 40/turn · 🂠2  ▲ Beto …  ■ Carla …  ★ … │
│ Latest: Carla spied on Germany · Beto bought Japan                   │
└──────────────────────────────────────────────────────────────────────┘
```

| Zone | Content |
|---|---|
| **Top bar** | Current round and limit; whose turn it is (color, symbol, power and name) and which phase it is in (FS-001 §2); pause and connection-problem indicators |
| **Map and track** | Layout approved in D-19: generated war table, vector map with flat colors and the track of spaces around it (FS-002) |
| **Player strip** | Per player: color, symbol, name, countries, complete blocs, base territorial income, number of cards, and whether they are a refugee or eliminated. Never cash or troops |
| **Latest event** | The last two or three public actions, from the public log |

## 3. What is shown on the map

Encoding from `assets/art-direction.md` §2:

| Information | How it looks |
|---|---|
| Owner | Fill with the player's color and their symbol in the center; free countries in a parchment tone |
| Complete bloc | Shared outline that lights up in the owner's color |
| Threat band | 0 to 3 marks under the symbol (militia, low, medium, high); never a number |
| Mortgaged | The country looks dimmed, with a mortgage stamp |
| Refugee | The refugee's icon over their protector's country (FS-007 §3.4) |
| Unowned country on the track | Space in a neutral tone; when owned, in its owner's color |

## 4. Highlights

Each public event has its short animation and its sound (`audio-direction.md` §3). While it plays, the board does not accept another animation on top; the following ones wait in a queue.

| Event | What it shows | Approximate duration |
|---|---|---|
| Rolling the dice | The dice fall (the same values as on the tablet) and the token moves forward | 2–3 s |
| Purchase | The country fills with the buyer's color | 1 s |
| Complete bloc | The outline lights up and the fanfare plays | 2 s |
| Attack declaration | Arrow from origin to target, attack sound (D-23) | 1.5 s |
| Combat | The two dice, the result and, if there is one, the retreat | 3 s |
| Conquest | The country changes color with the conquest sound (D-23) | 2 s |
| Espionage | A spotlight on the spied country, without a figure | 1.5 s |
| Mortgage, emergency sale, bankruptcy | Stamp or notice on the country and in “Latest event” | 1–2 s |
| Asylum | Request notice; if it is accepted, the refugee moves to their protector's country | 2 s |
| End of game | Results screen with the winner and public statistics | — |

The narrator announces the main events with pre-generated lines (D-17).

## 5. Pause and problems

- **Paused:** the board darkens and shows “Game paused”.
- **A disconnected player:** their tile in the player strip shows a warning, but the game goes on. If it is their turn, the console can roll the dice on their behalf (FS-001 §3).
- **The host loses the database or cannot save:** a full-screen warning and the game is paused (FS-013).

## 6. Audio

Sound comes from the board (`audio-direction.md` §1). Hybrid music in layers according to the phase of the game (D-18), effects per event and the narrator. Volume controls for music, effects and voice in the host settings.

## 7. Acceptance criteria

- **AC-017.1** (formerly AC-UX-02): on the real screen, at 2 m, four people identify in less than 5 s whose turn it is, who owns each country, which blocs are complete and which threat bands there are. Every color comes with its symbol.
- **AC-017.2:** the board never shows cash, exact troops or card contents, in any animation or screen (FS-011, AC-011.2).
- **AC-017.3:** the dice shown on the board are always the same as those shown on the tablet and those the host decided.
- **AC-017.4:** animations do not block the game: if several events arrive in a row, they are shown in order without losing any.
- **AC-017.5:** the board displays correctly at 1920×1080 and at 3840×2160.

## 8. Questions for the creator

1. ~~Layout?~~ Approved (D-37).
2. ~~Ranking during the game?~~ Only at the end (D-37).
