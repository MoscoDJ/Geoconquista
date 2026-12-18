# Lobby: create, join and start

> This is the English translation of [lobby.md](lobby.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-016 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | FS-001 §1 (setup); FS-009 (languages); FS-011 §2–§3 (roles, PIN, pairing); FS-014 (network modes, QR); D-36 (slice and the trade-off of mode 3); startup plan AC-TOD-01 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. Home screen (board)

When the host starts, the board shows:

- **New game** and, if there are any, **saved games** to resume.
- The console's **pairing code** and the host's address, in large type.
- The active **network mode**; in modes 2 and 3, also the QR of the Wi-Fi network (FS-014 §3).
- A warning if the host's port cannot be reached from the network (AC-014.4).

The actions on this screen are done **from the console**. The board only displays.

## 2. Pairing the console

1. The app is opened on the tablet; it asks for the host's address (it remembers it from the previous time).
2. The console asks for the pairing code and the person types it.
3. Once paired, the console shows: **New game**, **Resume** and **Host settings** (FS-014 §6).

## 3. Creating the room (console)

| Option | Values in the slice | Default |
|---|---|---|
| Room language (FS-009) | Spanish, English | Spanish |
| Game mode | Only `familiar_u18` in the slice (D-36) | `familiar_u18` |
| Track variant (FS-002) | The one the simulator sets in E4 | — |

When the room is created, the board switches to the **waiting room**: the QR to join in large size, the address written below and the list of seats.

## 4. Joining (phone)

1. The player scans the QR. In mode 3, the board reminds them that they must join the Wi-Fi network first.
2. They choose a **language** (by default, the browser's; FS-009 §3).
3. They type their **name** (maximum 16 characters).
4. They choose a free **color**. Each color comes with its symbol and its power name (§6).
5. They create a **4-digit PIN**, which they will need if they change phones (FS-011 §3).
6. **They accept the game mode**: the phone shows what kind of content the game has and the player accepts it (AC-TOD-01). In network mode 3, it also warns that their other apps will not have Internet while they play (D-36).

The seat appears on the board with the color, the symbol and the name. A player can change color as long as the game has not started.

## 5. Starting

- The console shows **Start** when there are between 3 and 6 players and all of them have accepted the mode.
- The host draws the seating order and shows it on the board with a short animation.
- Each player receives their starting cash on their phone (private).

## 6. Colors and powers

The colors and symbols of `assets/art-direction.md` §3. The narrator names each player by their power, because the voices are generated in advance (D-17); the name the player chose is also shown on screen.

| Color | Symbol | Power (es) | Power (en) |
|---|---|---|---|
| `#E69F00` | Circle | El Terremoto | Earthquake |
| `#56B4E9` | Triangle | El Tsunami | Tsunami |
| `#009E73` | Square | El Tornado | Tornado |
| `#F0E442` | Star | El Rayo | Lightning |
| `#D55E00` | Diamond | El Volcán | Volcano |
| `#CC79A7` | Hexagon | El Huracán | Hurricane |

The powers are **natural disasters** (D-39): forces that sweep across the map without resembling any country. The narrator says, for example, “Hurricane conquers Brazil”.

## 7. Resuming a saved game

1. On the console, **Resume** shows the saved games with their date, players and round.
2. The board shows the QR. Each player joins and **claims their seat with their PIN**. If they reconnect from the same phone as before, they get in automatically.
3. When all the seats are taken, the console shows **Continue**.

## 8. Acceptance criteria

- **AC-016.1:** the QR only allows choosing free seats; a color that is taken cannot be chosen.
- **AC-016.2:** the console cannot start with fewer than 3 or more than 6 players, or if any of them has not accepted the mode.
- **AC-016.3:** in network mode 3, the phone shows the warning that the other apps will not have Internet before accepting.
- **AC-016.4:** when resuming, a seat can only be recovered with its PIN or from the device that held it.
- **AC-016.5:** all the lobby texts exist in Spanish and English (FS-009).

## 9. Questions for the creator

1. ~~Power names?~~ Natural disasters (D-39).
2. ~~Free player name?~~ Yes, with a maximum of 16 characters (D-37).
