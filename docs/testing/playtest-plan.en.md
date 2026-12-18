# Plan for sessions with people

> This is the English translation of [playtest-plan.md](playtest-plan.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | D-01 (no paper prototype: the digital sessions are the first test with people); startup plan CE-01 to CE-09, §8.3 and the E5 row; `templates/session-report.md` |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. What for

The simulator measures pace and balance; only people can say whether the game is **fun**, whether negotiation works and whether the phone gets in the way. These sessions are the project's first test with people (D-01).

## 2. Sessions

| Session | When | Where | Players | Goal |
|---|---|---|---|---|
| **Internal tests** | During E5, as soon as a complete game can be played | Laptop, home network | 3–4, friends and family | Find bugs and confusing moments |
| **Slice sessions** (at least 3) | E5 | Laptop or Pi, home network | 4, with at least 2 who do not know the game | Measure CE-01, 02, 03 and 08 |
| **Acceptance session** | End of E5 | **Real Pi 5, offline mode** | 4 | Close E5: CE-04 to CE-07 with the real hardware and network |
| **MVP sessions** | E6 | Pi 5 | 3, 4, 5 and 6 | Complete games with all the rules and modes |

## 3. How it is prepared

- Versions of the game, the rules and the content written down; seed written down so the game can be reproduced.
- The network mode and the devices, written down.
- One person **facilitates**: explains the bare minimum, observes and takes notes. They do not help anyone play unless someone gets stuck, and they note it down.
- The host automatically saves the **timing log**: duration of each turn and of the game, and the round of the first bloc and of the first attack.

## 4. What is measured

| Criterion | Target | How |
|---|---|---|
| CE-01 Duration | 90–120 min with 3–4 players | Host log |
| CE-02 Turn without negotiation | Average of 60–90 s or less | Host log |
| CE-03 Phone use | Less than 30% feel they looked at the phone more than they wanted to | Survey |
| CE-06 Joining | Less than 60 s from the QR to the lobby | Facilitator's stopwatch |
| CE-08 Agency | Nobody goes more than 2 rounds without meaningful decisions | Observation |
| Understanding | After 3 rounds, a new player explains their situation, their blocs and the neighboring threats | Facilitator's question |

## 5. End-of-game survey

Five short questions, on each player's phone:

1. Did you have fun? (1–5)
2. Did you look at your phone more than you wanted to? (yes/no)
3. Was there any moment when you did not know what to do?
4. What was the best and the worst part?
5. Would you play again?

## 6. After each session

- A **session report** is filled in with the `templates/session-report.md` template.
- Each proposed change is classified: **figure** (adjusted in `parameters.md` without going back to G1), **rule** (goes back to G1) or **screen** (updates the UX document).
- No change is programmed without first going through its document (`AGENTS.md` §1).
