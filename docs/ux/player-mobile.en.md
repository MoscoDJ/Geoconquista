# Player's phone

> This is the English translation of [player-mobile.md](player-mobile.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-019 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | Vision (pillars 1 and 2, CE-03); FS-001 to FS-009; FS-011 §5–§7; FS-012 §4 and §8; audio-direction §1 (silent phones); D-13, D-22, D-24 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. Principles

- **The phone is looked at little** (CE-03: less than 30% feel they looked at it more than they wanted to). It shows only what the player needs **now**.
- **It is private:** this is where the player's cash, troops and cards are. None of that is seen on any other screen.
- **Silent:** only a short vibration when rolling the dice and when it is their turn (`audio-direction.md` §1).
- **One hand:** large buttons, in the lower half.

## 2. Structure

One main screen, **“Now”**, and three reference tabs.

| Tab | Content |
|---|---|
| **Now** | What the player can do at this moment (§3). If it is not their turn, what is happening and what is expected of them |
| **My countries** | Their countries with exact troops, mortgages, blocs and their progress (2/3), and whether they can recruit |
| **Cards** | Their hand (maximum 3), with the text of each card and whether it can be played now |
| **Map** | The public map with their exact troops on top of their countries; for the rest, only bands |

At the top, always: their color and symbol, their **cash** and the connection status.

## 3. “Now”, phase by phase (FS-001 §2)

| Moment | What they see and do |
|---|---|
| **Not their turn** | Who is playing and what they are doing. The responses that concern them are enabled: trade offers, asylum requests and, if they are attacked, **swipe to defend** |
| **Phase 1, income** | A summary: “+25 income, −4 upkeep”. If any troop was disbanded for lack of money, it tells them |
| **Phase 2, dice** | **Swipe up** to roll (S1). It vibrates on the roll and shows “Rolling…” until the dice fall on the tablet |
| **Phase 4, space** | Free country: **Buy** or **Don't buy**, with the price and their cash. Someone else's country: the tariff they pay. Mail space: the card drawn. If they have to pay and cannot afford it: **liquidation** (§4) |
| **Phase 5, actions** | Buttons for what is available: **Trade**, **Play card**, **Mortgage**, and the **strategic action** (Recruit, Move or Attack). What cannot be done does not appear |
| **Phase 6, end** | **End turn** |

**Strategic action flows:**

- **Recruit:** they choose a complete bloc and spread up to 2 troops per bloc among their countries; they see the cost before confirming.
- **Move:** they choose the origin, a neighboring target and how many troops.
- **Attack:** they choose the origin and a neighboring target, and how many troops they commit (N, in secret). Before the dice they can **back out**. Afterwards, they swipe to roll their die.

Every action shows a **summary and asks for confirmation**; while the host responds, the screen shows “Sending…” and blocks other actions (FS-012 §8).

## 4. Liquidation (not enough to pay)

When the player must pay another player and does not have enough cash (FS-004 §5–§6):

1. The phone shows how much is missing and blocks everything else.
2. Options: **mortgage** countries (with the amount each one gives) and **offer an emergency sale** to another player.
3. When the cash is enough, the payment is made automatically.
4. If there is nothing left to mortgage and nobody agrees to buy, the phone shows **Declare bankruptcy** with what it implies, and the player confirms.

## 5. Offers and asylum

- **Trade:** they choose with whom, which countries they give and receive, and how much money. The other player receives the offer on their phone and accepts or rejects it. If it fails, the error is generic (FS-012 §6).
- **Request asylum** (FS-007 §3): when they lose their last country, the phone shows which players they can request it from and which cards they offer. Whoever receives the request sees the cards offered and responds **Take in** or **Reject**.

## 6. Privacy at the table

Cash and troops are visible on screen, but others can glance at the phone. A **“discreet mode”** setting, off by default, hides the figures until the player presses and holds a button (D-37).

## 7. Acceptance criteria

- **AC-019.1:** the phone only shows the actions that the engine allows at that moment; the others do not appear.
- **AC-019.2:** no action is applied without a summary and a confirmation from the player.
- **AC-019.3:** with a pending command or with no connection, the screen indicates it and blocks new actions (AC-012.5).
- **AC-019.4:** the phone makes no sound; it only vibrates on the roll and when the player's turn starts.
- **AC-019.5:** during a liquidation, the player cannot do anything else until they pay or declare bankruptcy.
- **AC-019.6:** a player's phone view never contains another player's private data (AC-011.1).

## 8. Questions for the creator

1. ~~Structure?~~ Approved (D-37).
2. ~~Discreet mode?~~ Yes, off by default (D-37).
