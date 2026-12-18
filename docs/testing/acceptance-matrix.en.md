# Acceptance matrix

> This is the English translation of [acceptance-matrix.md](acceptance-matrix.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | Acceptance criteria of FS-001 to FS-020; [test strategy](test-strategy.en.md); startup plan CE-09 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

Each acceptance criterion of the specs, with the test level that covers it and the stage in which it is verified. The list is **generated** from the documents: if a spec adds or removes a criterion, the matrix is regenerated, and continuous integration checks that none is missing (`test-strategy.md` §3).

**Status:** `Pending` until the test exists; `Green` when it passes, with the link to the test or to the session report that proves it.

110 criteria in 18 specs.

| ID | Spec | Criterion (summary) | Test level | Stage | Status |
|---|---|---|---|---|---|
| AC-001.1 | [gameplay/core-loop.md](../gameplay/core-loop.en.md) | with the same seed and the same sequence of commands, the game produces exactly the same result, dice inc… | Engine: scenarios | E4 | Pending |
| AC-001.2 | [gameplay/core-loop.md](../gameplay/core-loop.en.md) | a player who tries to recruit and attack in the same turn gets a rejection on the second action. | Engine: scenarios | E4 | Pending |
| AC-001.3 | [gameplay/core-loop.md](../gameplay/core-loop.en.md) | a roll-dice command out of turn, or from a player who is not taking part in the combat, is rejected on the se… | Engine: scenarios | E4 | Pending |
| AC-001.4 | [gameplay/core-loop.md](../gameplay/core-loop.en.md) | a player with 3 cards who draws a fourth ends up with 3 cards, after choosing which one to discard. | Engine: scenarios | E4 | Pending |
| AC-001.5 | [gameplay/core-loop.md](../gameplay/core-loop.en.md) | playing a card in phase 5 does not prevent taking the strategic action of the same turn afterwards. | Engine: scenarios | E4 | Pending |
| AC-001.6 | [gameplay/core-loop.md](../gameplay/core-loop.en.md) | the public view and the console view show the number of cards each player has and never their content. | Engine: scenarios | E4 | Pending |
| AC-001.7 | [gameplay/core-loop.md](../gameplay/core-loop.en.md) | when drawing from an empty deck that has a discard pile, the discard pile is shuffled with the seed and the card is drawn from the new deck; with no… | Engine: scenarios | E4 | Pending |
| AC-002.1 | [gameplay/board-and-map.md](../gameplay/board-and-map.en.md) | with variant A, the track has 32 spaces and each of the 24 countries appears exactly once. | Engine: scenarios | E4 | Pending |
| AC-002.2 | [gameplay/board-and-map.md](../gameplay/board-and-map.en.md) | a token on space 30 that moves forward 5 ends on space 3. | Engine: scenarios | E4 | Pending |
| AC-002.3 | [gameplay/board-and-map.md](../gameplay/board-and-map.en.md) | passing Start does not change the treasury. | Engine: scenarios | E4 | Pending |
| AC-002.4 | [gameplay/board-and-map.md](../gameplay/board-and-map.en.md) | with variant B, landing on a bloc with no free countries pays the tariff to the player with the most countries in the bloc; … | Engine: scenarios | E4 | Pending |
| AC-002.5 | [gameplay/board-and-map.md](../gameplay/board-and-map.en.md) | landing on Tax Office, Immigration, Messaging or Truth or Dare in the slice does not change the game state, except for t… | Engine: scenarios | E4 | Pending |
| AC-004.1 | [gameplay/economy.md](../gameplay/economy.en.md) | a player with 3 countries, 4 troops and 7 in cash collects 10 + 15 − 4 = 21 at the start of their turn and ends with 2… | Engine: scenarios | E4 | Pending |
| AC-004.2 | [gameplay/economy.md](../gameplay/economy.en.md) | a player with 0 in cash, 2 countries and 14 troops (8 in `BRA`, 6 in `ARG`) collects 20 and owes 24 in upkee… | Engine: scenarios | E4 | Pending |
| AC-004.3 | [gameplay/economy.md](../gameplay/economy.en.md) | a player with 4 in cash and `BRA` (price 20) lands on a country with a tariff of 10. They mortgage `BRA` and receive 10, pa… | Engine: scenarios | E4 | Pending |
| AC-004.4 | [gameplay/economy.md](../gameplay/economy.en.md) | a deal that would hand over a country with troops, without authorizing their demobilization, is rejected without changing anything. | Engine: scenarios | E4 | Pending |
| AC-004.5 | [gameplay/economy.md](../gameplay/economy.en.md) | a deal that would leave the seller without countries is rejected. | Engine: scenarios | E4 | Pending |
| AC-004.6 | [gameplay/economy.md](../gameplay/economy.en.md) | a country bought through trade in global turn $t$ with 4 players cannot be traded again before t… | Engine: scenarios | E4 | Pending |
| AC-004.7 | [gameplay/economy.md](../gameplay/economy.en.md) | no view other than the owner's contains their exact cash. | Engine: scenarios | E4 | Pending |
| AC-004.8 | [gameplay/economy.md](../gameplay/economy.en.md) | landing on a mortgaged country does not collect a tariff; the owner of a mortgaged country does not receive its per-country income. | Engine: scenarios | E4 | Pending |
| AC-004.9 | [gameplay/economy.md](../gameplay/economy.en.md) | a player with a complete bloc, one of whose countries is mortgaged, cannot recruit with that bloc until… | Engine: scenarios | E4 | Pending |
| AC-004.10 | [gameplay/economy.md](../gameplay/economy.en.md) | paying off the mortgage on a country with a price of 30 costs 17 (15 + 10%, rounded up). | Engine: scenarios | E4 | Pending |
| AC-004.11 | [gameplay/economy.md](../gameplay/economy.en.md) | a player with 2 in cash and a single country, already mortgaged and with 3 troops, owes a tariff of 10 and nobody bu… | Engine: scenarios | E4 | Pending |
| AC-004.12 | [gameplay/economy.md](../gameplay/economy.en.md) | in any payment between players, what the creditor receives equals what the debtor pays. | Engine: scenarios | E4 | Pending |
| AC-005.1 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.en.md) | a player without any complete bloc cannot recruit. | Engine: scenarios | E4 | Pending |
| AC-005.2 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.en.md) | with 2 complete blocs, the maximum per turn is 4 troops, and each one goes to a country of the bloc that generated it. | Engine: scenarios | E4 | Pending |
| AC-005.3 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.en.md) | moving troops to a country that is not a neighbor, or that is not one's own, is rejected. | Engine: scenarios | E4 | Pending |
| AC-005.4 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.en.md) | a country that goes from 2 to 3 troops changes from the “low” to the “medium” band in other players' views; one that goes from 3 to 4,… | Engine: scenarios | E4 | Pending |
| AC-005.5 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.en.md) | no public view, console view or other player's view contains the exact troop figure of a country, except th… | Engine: scenarios | E4 | Pending |
| AC-005.6 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.en.md) | when espionage ends, the spy's view goes back to showing only the band. | Engine: scenarios | E4 | Pending |
| AC-006.1 | [gameplay/combat.md](../gameplay/combat.en.md) | N = 1 against the militia. Dice 6 and 1: Attack 7 > Defense 3. The attacker wins, with no losses, and occupies with 1 troop. | Engine: scenarios | E4 | Pending |
| AC-006.2 | [gameplay/combat.md](../gameplay/combat.en.md) | N = 1 against D = 5. For all 36 dice combinations the defender wins; the attacker loses their troop and the def… | Engine: scenarios | E4 | Pending |
| AC-006.3 | [gameplay/combat.md](../gameplay/combat.en.md) | N = 4 against D = 3, with the defender owning a neighboring country. Dice 5 and 2: Attack 9 > Defense 6. The attacker loses no… | Engine: scenarios | E4 | Pending |
| AC-006.4 | [gameplay/combat.md](../gameplay/combat.en.md) | the same case, with no neighboring own countries for the defender. The defender loses all 3 troops. | Engine: scenarios | E4 | Pending |
| AC-006.5 | [gameplay/combat.md](../gameplay/combat.en.md) | the defender has two neighboring own countries, `DEU` and `FRA`. The retreat goes to `DEU`. | Engine: scenarios | E4 | Pending |
| AC-006.6 | [gameplay/combat.md](../gameplay/combat.en.md) | N = 2 against D = 4. Dice 1 and 6: Attack 3, Defense 11, difference 8. The attacker loses 2 (all those comm… | Engine: scenarios | E4 | Pending |
| AC-006.7 | [gameplay/combat.md](../gameplay/combat.en.md) | in any combat, final troops = initial troops − losses. No troop is duplicated when occupying or retr… | Engine: scenarios | E4 | Pending |
| AC-006.8 | [gameplay/combat.md](../gameplay/combat.en.md) | declaring an attack against a country with no owner is rejected. | Engine: scenarios | E4 | Pending |
| AC-006.9 | [gameplay/combat.md](../gameplay/combat.en.md) | after any combat, no other player's view contains N, D or the exact losses. | Engine: scenarios | E4 | Pending |
| AC-007.1 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | a player with 3 complete blocs at the close of round 6 who keeps them at the close of round 7 wins at the cl… | Engine: scenarios | E4 | Pending |
| AC-007.2 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | with 4 players, the game ends at the close of round 12, and whoever has the most countries wins. | Engine: scenarios | E4 | Pending |
| AC-007.3 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | a player who loses their last country with no cards is eliminated without an asylum request. | Engine: scenarios | E4 | Pending |
| AC-007.4 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | a player with 1 card who loses their last country, and who is rejected by all the other players, is eliminated… | Engine: scenarios | E4 | Pending |
| AC-007.5 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | if the protector accepts, the offered card passes to their hand, and the refugee keeps their turn without a strategic acti… | Engine: scenarios | E4 | Pending |
| AC-007.6 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | a refugee who buys a free country stops being a refugee and regains the strategic action from their next … | Engine: scenarios | E4 | Pending |
| AC-007.7 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | a player who starts with 0 countries and has not yet bought any is not a refugee and cannot be eliminated. | Engine: scenarios | E4 | Pending |
| AC-007.8 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | the public view shows who is sheltering whom, never which cards were handed over. | Engine: scenarios | E4 | Pending |
| AC-007.9 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.en.md) | no command allows the protector to end an asylum. | Engine: scenarios | E4 | Pending |
| AC-009.1 | [product/localization.md](../product/localization.en.md) | with the same seed and the same commands, a game with the room in `es` and another in `en` produce exactly the sa… | Screens and end-to-end | E5 | Pending |
| AC-009.2 | [product/localization.md](../product/localization.en.md) | a player with their phone in `en` in an `es` room sees their private texts in English, and the board stays in Spani… | Screens and end-to-end | E5 | Pending |
| AC-009.3 | [product/localization.md](../product/localization.en.md) | content validation rejects a card, space or interface text without a Spanish or English entry, … | Screens and end-to-end | E5 | Pending |
| AC-009.4 | [product/localization.md](../product/localization.en.md) | in an English room without an English narrator catalog, the narrator says the line in Spanish. | Screens and end-to-end | E5 | Pending |
| AC-009.5 | [product/localization.md](../product/localization.en.md) | no visible interface text is written directly in the code: a test goes through the screens and… | Screens and end-to-end | E5 | Pending |
| AC-010.1 | [architecture/system-context.md](../architecture/system-context.en.md) | `packages/engine` does not depend on any network, disk, thread or clock library; a build test che… | Engine: build and properties | E4 | Pending |
| AC-010.2 | [architecture/system-context.md](../architecture/system-context.en.md) | with the same seed, the same content and the same sequence of commands, the engine produces exactly the sa… | Engine: build and properties | E4 | Pending |
| AC-010.3 | [architecture/system-context.md](../architecture/system-context.en.md) | the host executable starts and serves the three screens without accessing the Internet (see FS-014). | Engine: build and properties | E4 | Pending |
| AC-011.1 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.en.md) | for any state, including random states from the property-based tests, `vista_jugador(i)` does not cont… | Privacy (properties) | E4 | Pending |
| AC-011.2 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.en.md) | `vista_consola` and `vista_publica` contain no exact troop figure, no cash and not the order of … | Privacy (properties) | E4 | Pending |
| AC-011.3 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.en.md) | rankings, charts, notices and the public log are computed only from public fields; an automated test v… | Privacy (properties) | E4 | Pending |
| AC-011.4 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.en.md) | for each observer, two histories with the same authorized data produce the same views. Complete se… | Privacy (properties) | E4 | Pending |
| AC-011.5 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.en.md) | a message that declares another player or another role changes neither the permissions nor the view; an unpaired `/consola`… | Protocol and server | E5 | Pending |
| AC-011.6 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.en.md) | `/tablero` is only served with its role from `127.0.0.1`; from another IP it is rejected. | Protocol and server | E5 | Pending |
| AC-011.7 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.en.md) | the host settings are only accepted from a paired console and outside a game in progress. | Protocol and server | E5 | Pending |
| AC-012.1 | [architecture/protocol.md](../architecture/protocol.en.md) | a duplicate with the same ID and the same parameters returns the saved result without being applied again, ev… | Protocol and server | E5 | Pending |
| AC-012.2 | [architecture/protocol.md](../architecture/protocol.en.md) | two incompatible concurrent commands do not spend the same cash, troop or country twice. After restarting the… | Protocol and server | E5 | Pending |
| AC-012.3 | [architecture/protocol.md](../architecture/protocol.en.md) | a phone suspended for 5 minutes recovers its synchronized view in less than 5 s when it wakes up, without losing the ses… | Protocol and server | E5 | Pending |
| AC-012.4 | [architecture/protocol.md](../architecture/protocol.en.md) | if an old connection of a device that has already opened another one expires, the device still appears as connected. | Protocol and server | E5 | Pending |
| AC-012.5 | [architecture/protocol.md](../architecture/protocol.en.md) | with a pending command or with no connection, the screen blocks new actions and shows it; on reconnecting, the co… | Protocol and server | E5 | Pending |
| AC-012.6 | [architecture/protocol.md](../architecture/protocol.en.md) | a screen with another protocol version receives `version_incompatible` and cannot send commands. | Protocol and server | E5 | Pending |
| AC-012.7 | [architecture/protocol.md](../architecture/protocol.en.md) | no error message contains another player's data with `propietario` or `partes_tratado` visibility. | Protocol and server | E5 | Pending |
| AC-012.8 | [architecture/protocol.md](../architecture/protocol.en.md) | changing a message in `packages/protocol` without regenerating the types makes continuous integration fail. | Protocol and server | E5 | Pending |
| AC-013.1 | [architecture/persistence.md](../architecture/persistence.en.md) | after a power cut, every confirmed command is preserved, including the last one. A command in flight may … | Persistence: manual power cut | G2b | Pending |
| AC-013.2 | [architecture/persistence.md](../architecture/persistence.en.md) | a game saved with other versions of the rules or the content is rejected with a clear message. | Persistence | E5 | Pending |
| AC-013.3 | [architecture/persistence.md](../architecture/persistence.en.md) | rebuilding a game from scratch with all its events gives the same state as recovering it from the latest sn… | Persistence | E5 | Pending |
| AC-013.4 | [architecture/persistence.md](../architecture/persistence.en.md) | a database that does not pass `integrity_check` is opened read-only and the board indicates it. | Persistence | E5 | Pending |
| AC-013.5 | [architecture/persistence.md](../architecture/persistence.en.md) | on the Pi 5 with SSD, the p99 save time per command is ≤ 50 ms. | Persistence: manual power cut | G2b | Pending |
| AC-014.1 | [architecture/offline-lan.md](../architecture/offline-lan.en.md) | with the Internet connection and external DNS blocked, a game is created, played, saved and resumed without an… | End-to-end | E5 | Pending |
| AC-014.2 | [architecture/offline-lan.md](../architecture/offline-lan.en.md) | in mode 3, an Android device with mobile data on stays on the Pi's Wi-Fi and keeps the game. | Real devices | G2b | Pending |
| AC-014.3 | [architecture/offline-lan.md](../architecture/offline-lan.en.md) | in modes 2 and 3, the Wi-Fi network QR connects an Android device and an iPhone without typing the password. | Real devices | G2b | Pending |
| AC-014.4 | [architecture/offline-lan.md](../architecture/offline-lan.en.md) | if the host's port is not reachable from the local network, the board indicates it. | End-to-end | E5 | Pending |
| AC-014.5 | [architecture/offline-lan.md](../architecture/offline-lan.en.md) | on the first boot with no known networks, the Pi offers mode 3 and the tablet can configure it from the cons… | Real devices | G2b | Pending |
| AC-015.1 | [architecture/deployment.md](../architecture/deployment.en.md) | the host starts as a service after the Pi is switched on, and the board appears full screen without intervention. | Deployment on the Pi | G2b / E7 | Pending |
| AC-015.2 | [architecture/deployment.md](../architecture/deployment.en.md) | after a process failure, the service restarts it and the screens reconnect on their own. | Deployment on the Pi | G2b / E7 | Pending |
| AC-015.3 | [architecture/deployment.md](../architecture/deployment.en.md) | updating the executable keeps the saved games. | Deployment on the Pi | G2b / E7 | Pending |
| AC-015.4 | [architecture/deployment.md](../architecture/deployment.en.md) | the 64-bit ARM executable works on the Pi 5 with 64-bit Raspberry Pi OS. | Deployment on the Pi | G2b / E7 | Pending |
| AC-016.1 | [ux/lobby.md](../ux/lobby.en.md) | the QR only allows choosing free seats; a color that is taken cannot be chosen. | Screens and end-to-end | E5 | Pending |
| AC-016.2 | [ux/lobby.md](../ux/lobby.en.md) | the console cannot start with fewer than 3 or more than 6 players, or if any of them has not accepted the mode. | Screens and end-to-end | E5 | Pending |
| AC-016.3 | [ux/lobby.md](../ux/lobby.en.md) | in network mode 3, the phone shows the warning that the other apps will not have Internet before accepting. | Screens and end-to-end | E5 | Pending |
| AC-016.4 | [ux/lobby.md](../ux/lobby.en.md) | when resuming, a seat can only be recovered with its PIN or from the device that held it. | Screens and end-to-end | E5 | Pending |
| AC-016.5 | [ux/lobby.md](../ux/lobby.en.md) | all the lobby texts exist in Spanish and English (FS-009). | Screens and end-to-end | E5 | Pending |
| AC-017.1 | [ux/public-display.md](../ux/public-display.en.md) | on the real screen, at 2 m, four people identify in less than 5 s whose turn it is, who owns each… | Session with people at 2 m | E5 | Pending |
| AC-017.2 | [ux/public-display.md](../ux/public-display.en.md) | the board never shows cash, exact troops or card contents, in any animation or screen (FS… | Screens and end-to-end | E5 | Pending |
| AC-017.3 | [ux/public-display.md](../ux/public-display.en.md) | the dice shown on the board are always the same as those shown on the tablet and those the host decided. | Screens and end-to-end | E5 | Pending |
| AC-017.4 | [ux/public-display.md](../ux/public-display.en.md) | animations do not block the game: if several events arrive in a row, they are shown in order without losing an… | Screens and end-to-end | E5 | Pending |
| AC-017.5 | [ux/public-display.md](../ux/public-display.en.md) | the board displays correctly at 1920×1080 and at 3840×2160. | Screens and end-to-end | E5 | Pending |
| AC-018.1 | [ux/admin-tablet.md](../ux/admin-tablet.en.md) | the console neither receives nor shows anyone's cash, exact troops or cards (AC-011.2). | Screens and end-to-end | E5 | Pending |
| AC-018.2 | [ux/admin-tablet.md](../ux/admin-tablet.en.md) | “Roll for a player” only appears after 15 s without rolling, only for the player whose turn it is to roll, and it stays in the … | Screens and end-to-end | E5 | Pending |
| AC-018.3 | [ux/admin-tablet.md](../ux/admin-tablet.en.md) | the console's dice are the same as the board's and those the host decided. | Screens and end-to-end | E5 | Pending |
| AC-018.4 | [ux/admin-tablet.md](../ux/admin-tablet.en.md) | the tablet's screen does not turn off while the app is open (checked in S1). | Screens and end-to-end | E5 | Pending |
| AC-018.5 | [ux/admin-tablet.md](../ux/admin-tablet.en.md) | the host settings cannot be opened during a game in progress. | Screens and end-to-end | E5 | Pending |
| AC-019.1 | [ux/player-mobile.md](../ux/player-mobile.en.md) | the phone only shows the actions that the engine allows at that moment; the others do not appear. | Screens and end-to-end | E5 | Pending |
| AC-019.2 | [ux/player-mobile.md](../ux/player-mobile.en.md) | no action is applied without a summary and a confirmation from the player. | Screens and end-to-end | E5 | Pending |
| AC-019.3 | [ux/player-mobile.md](../ux/player-mobile.en.md) | with a pending command or with no connection, the screen indicates it and blocks new actions (AC-012.5). | Screens and end-to-end | E5 | Pending |
| AC-019.4 | [ux/player-mobile.md](../ux/player-mobile.en.md) | the phone makes no sound; it only vibrates on the roll and when the player's turn starts. | Screens and end-to-end | E5 | Pending |
| AC-019.5 | [ux/player-mobile.md](../ux/player-mobile.en.md) | during a liquidation, the player cannot do anything else until they pay or declare bankruptcy. | Screens and end-to-end | E5 | Pending |
| AC-019.6 | [ux/player-mobile.md](../ux/player-mobile.en.md) | a player's phone view never contains another player's private data (AC-011.1). | Screens and end-to-end | E5 | Pending |
| AC-020.1 | [content/card-catalog-and-governance.md](../content/card-catalog-and-governance.en.md) | the validator rejects, in continuous integration and at startup, any card without a mode, without `estado_editorial`… | Content | E4 | Pending |
| AC-020.2 | [content/card-catalog-and-governance.md](../content/card-catalog-and-governance.en.md) | in each mode, the game only loads and draws cards classified for that mode. | Content | E4 | Pending |
| AC-020.3 | [content/card-catalog-and-governance.md](../content/card-catalog-and-governance.en.md) | with the same seed, the order of each deck is the same; when a deck runs out, the discard pile is shuffled with the same ge… | Content | E4 | Pending |
| AC-020.4 | [content/card-catalog-and-governance.md](../content/card-catalog-and-governance.en.md) | the order of the decks does not appear in any view (AC-011.2). | Content | E4 | Pending |
