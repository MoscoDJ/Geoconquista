# Content catalog and editorial governance

> This is the English translation of [card-catalog-and-governance.md](card-catalog-and-governance.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-020 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | Startup plan §6.4 and §8.2 (AC-CONT-01, AC-MODE-01); `templates/card.md`; FS-001 §4 (cards in hand); FS-005 §4 (espionage); FS-009 and D-30 (texts in Spanish and English); D-36 (slice content); `AGENTS.md` §6 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. What content is

Everything the game **reads** that is not in the code:

| Content | Where it lives | Format |
|---|---|---|
| Map: countries, blocs, adjacencies | `packages/content/data/mapa.toml` | TOML |
| Map geometry (drawing) | `packages/content/data/mapa-geometria.json` | JSON generated from Natural Earth (FS-003) |
| Parameters (FS-008) | `packages/content/data/parametros.toml` | TOML |
| Cards | `packages/content/data/cartas/<mazo>.toml` | TOML |
| Interface texts | `apps/client/src/i18n/es.json` and `en.json` | JSON |
| Narrator lines | `packages/content/data/narrador.toml` | TOML, with the path of each audio file |

**Why TOML** for what is written by hand: it is easy to read and edit, it supports multi-line texts and comments, and Rust validates it with the same types as the engine. It is the most convenient option for anyone who wants to contribute cards. The interface texts go in JSON because that is what the web's language libraries use.

## 2. Card schema

It follows the `templates/card.md` template:

```toml
[[carta]]
id = "CARD-correo-001"
mazo = "correo"
modos = ["familiar_u18", "familiar_18", "party_18", "party_extreme_18", "parejas_18"]
intensidad = 1
visibilidad = "propietario"          # se guarda en la mano: privada
estado_editorial = "aprobado"
revisado_por = "creador"
copias = 8
efecto = { tipo = "espionaje", objetivo = "pais_rival" }   # definido en FS-005 §4

[carta.texto.es]
titulo = "Filtración"
cuerpo = "Elige un país de un rival. Solo tú ves cuántas tropas tiene allí."

[carta.texto.en]
titulo = "The Leak"
cuerpo = "Choose a rival's country. Only you see how many troops it has."
```

- **`efecto`** is always a **reference to an effect defined in an approved spec**, with its parameters. Never free-form code.
- **Effects available in the slice:** only `espionaje` (FS-005 §4). Each new effect needs its spec before it can be used on a card.
- **Texts:** Spanish and English are mandatory (D-30); Spanish is the reference.

## 3. Decks

- Each special space has its deck (FS-002 §3). In the slice only **Mail** exists, with **8 copies of “The Leak”** (`copias`, D-40).
- The engine shuffles each deck with its seeded generator at the start of the game. The order has `sistema` visibility (FS-011).
- **Exhausted deck** (FS-001 §4, D-40): the discard pile is shuffled with the same generator and forms a new deck. If there is no discard pile either, the space has no effect.
- The game only loads cards whose `modos` include the chosen mode (AC-MODE-01).

## 4. Editorial governance

| Status | Meaning | Who changes it |
|---|---|---|
| `borrador` | Written, not reviewed | Whoever writes it |
| `revisado` | Reviewed by a person other than the one who wrote it | Reviewer |
| `aprobado` | Can go into a game | The creator |

- Only `aprobado` cards, **in both languages**, go into a game.
- **Strictest-mode rule:** a card that is in several modes is reviewed against the criteria of the strictest one it includes. Anything for `familiar_u18` is reviewed separately (startup plan §6.4).
- **+18 content:** the decks for `familiar_18`, `party_18`, `party_extreme_18` and `parejas_18` go in separate, clearly labeled files (DEC-12). Community contributions go through editorial review before they get in (`CONTRIBUTING.md`).
- **Standing limits:** no ethnic, religious or national stereotypes, and no real leaders; in Truth or Dare a player can always pass, and no dare requires harm, mandatory alcohol or non-consensual contact.

## 5. Validation

The content validator runs **in continuous integration and when the host starts**, and rejects:

- a card without a mode, without Spanish or English text, or with an `estado_editorial` other than `aprobado` in a game deck;
- an effect that is not defined in a spec;
- a `familiar_u18` card with an intensity greater than 1;
- a country, bloc or adjacency of the map that does not comply with FS-003 (24 countries, 8 blocs of 3, connected blocs);
- a parameter that is missing or out of range.

## 6. Questions for the creator

1. ~~Exhausted deck?~~ Approved and added to FS-001 §4 (D-40).
2. ~~8 copies of “The Leak”?~~ Yes (D-40); the simulator will tell whether it needs adjusting.

## 7. Acceptance criteria

- **AC-020.1** (formerly AC-CONT-01): the validator rejects, in continuous integration and at startup, any card without a mode, without `estado_editorial` `aprobado`, without Spanish or English text, with an effect not defined in a spec, or from `familiar_u18` with an intensity greater than 1.
- **AC-020.2** (formerly AC-MODE-01): in each mode, the game only loads and draws cards classified for that mode.
- **AC-020.3:** with the same seed, the order of each deck is the same; when a deck runs out, the discard pile is shuffled with the same generator.
- **AC-020.4:** the order of the decks does not appear in any view (AC-011.2).
