# Glossary and translation guide

> This is the English translation of [glossary.md](glossary.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | D-29 (bilingual documentation); D-28 and D-30 (bilingual game) |

The documentation is written in Spanish, which is the canonical version, and each document has its English translation in `<nombre>.en.md` (D-29). This glossary fixes the terms so that all the translations say the same thing.

## 1. Translation rules

- **File:** the translation of `ruta/nombre.md` is `ruta/nombre.en.md`. The original is not modified.
- **Opening note:** right below the title goes, separated by blank lines:
  `> This is the English translation of [nombre.md](nombre.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).`
- **Fidelity:** everything is translated, without adding, removing or summarizing. Titles, tables, lists, order, emphasis and strikethroughs are kept.
- **Style:** clear, natural English, with short sentences like the original.
- **Not translated:**
  - the IDs (`D-##`, `FS-###`, `AC-###.#`, `ADR-###`, `P-##`, `H-##`, `DEC-##`, `R-##`, `CE-##`, `RK-##`, `G0`–`G3`, `E0`–`E7`, `A0`–`A3`, `S1`–`S5`);
  - the statuses (`APROBADO`, `PROPUESTO`, `PENDIENTE`, `OBSOLETO`) and the output contract tokens;
  - the mode, visibility and data identifiers, the protocol actions, the error codes, the ISO country codes, the routes (`/tablero`), the file paths in backticks, the code blocks, the URLs and the formulas. **Exception:** text diagrams (`text` blocks) are translated, keeping their shape.
- **Links:** a Markdown link to a document that has a translation points to its `.en.md`. Exceptions: `roadmap/plan-de-arranque.md`, `Contexto/`, `LICENSE`, `DCO` and `LICENSES/CC-BY-SA-4.0.txt`. File names in backticks in the text do not change.
- **Typography:** «…» → “…”; decimal comma → point (“27,8 %” → “27.8%”); thousands separator → comma (“1 798” → “1,798”); “3.ª” → “3rd”; dates always in ISO format (`2026-12-17`).
- **People:** *they/them* is used for the creator and the players.

## 2. Terms

### Project and process

| Spanish | English |
|---|---|
| creador | creator |
| puerta (G0…) / etapa (E0…) | gate / stage |
| plan de arranque | startup plan |
| reglas v0 | v0 rules |
| criterio de aceptación | acceptance criterion |
| ficha de activo / ficha de carta / ficha de parámetros | asset brief / card sheet / parameter sheet |
| acta de sesión / manifiesto | session report / manifest |
| exploración (`exploracion/`) | exploration |
| aportar / aportación | contribute / contribution |
| marca (`MARCA.md`) | trademark |
| tanda (de documentos) | batch |
| integración continua | continuous integration |
| hallazgo | finding |

### Game

| Spanish | English |
|---|---|
| tablero (público) / consola / móvil | (public) board / console / phone |
| recorrido / casilla / Salida | track / space / Start |
| país / bloque / bloque completo | country / bloc / complete bloc |
| vecindad, vecino; terrestre / marítima / corredor | adjacency, neighbor; land / sea / corridor |
| potencia | power |
| El Terremoto / El Tsunami / El Tornado / El Rayo / El Volcán / El Huracán (D-39) | Earthquake / Tsunami / Tornado / Lightning / Volcano / Hurricane |
| tesorería / efectivo / saldo | treasury / cash / balance |
| ingreso / ingreso territorial base | income / base territorial income |
| arancel / perdonar el arancel | tariff / waive the tariff |
| hipoteca / hipotecar / levantar la hipoteca | mortgage / mortgage (verb) / pay off the mortgage |
| venta de emergencia / quiebra | emergency sale / bankruptcy |
| liquidación (pagar sin efectivo suficiente) | liquidation |
| disolverse (tropas sin pagar) | be disbanded |
| desistir (de un ataque) | back out |
| acoger / rechazar (asilo) | take in / reject |
| mantenimiento (de tropas) / desmovilizar | upkeep / demobilize |
| tropa real / milicia | real troop / militia |
| banda de amenaza: milicia, baja, media, alta | threat band: militia, low, medium, high |
| niebla de guerra | fog of war |
| reclutar / mover / atacar / acción estratégica | recruit / move / attack / strategic action |
| retirada / cercado | retreat / encircled |
| espionaje | espionage |
| carta / mano / mazo / descarte | card / hand / deck / discard pile |
| Hacienda / Migración / Correo / Mensajería / Verdad o Reto | Tax Office / Immigration / Mail / Messaging / Truth or Dare |
| carta «Filtración» | “The Leak” card |
| asilo político / asilado / anfitrión del asilo | political asylum / refugee / protector |
| perder su gobierno / eliminado | lose their government / eliminated |
| dominio / sumisión / vasallaje / tratado | domination / submission / vassalage / treaty |
| partida | game |
| ronda / turno / fase | round / turn / phase |
| lanzar por un jugador (consola) | roll for a player |
| matriz de revelaciones / revelación | disclosure matrix / disclosure |
| dados / deslizar el dedo | dice / swipe |
| narrador / sala de guerra | narrator / war room |
| dirección de arte / de audio | art direction / audio direction |

Blocs: Latinoamérica → Latin America; Pacífico Norte → North Pacific; Europa occidental → Western Europe; Europa oriental → Eastern Europe; Asia oriental → East Asia; Medio Oriente → Middle East; África → Africa; Asia del Sur → South Asia. Countries: standard English name.

### Architecture

| Spanish | English |
|---|---|
| host (la máquina que hace de servidor) | host |
| anfitrión (rol que configura el host) / ajustes del anfitrión | host operator / host settings |
| sala / asiento / sala de espera | room / seat / waiting room |
| «Ahora» / pestañas de consulta / modo discreto | “Now” / reference tabs / discreet mode |
| último suceso | latest event |
| emparejar (la consola) / código de emparejamiento | pair / pairing code |
| sesión / token de sesión | session / session token |
| motor de reglas | rules engine |
| comando / evento / vista / proyección | command / event / view / projection |
| versión esperada | expected version |
| idempotencia | idempotency |
| conexión vigente | current connection |
| latido | heartbeat |
| registro de eventos / instantánea | event log / snapshot |
| modo de red: red de casa / hotspot de la Pi / sin conexión | network mode: home network / Pi hotspot / offline |
| comprobación de conectividad | connectivity check |
| cortafuegos | firewall |
| copia en caliente (SQLite) | online backup |
| kiosko | kiosk |
| vertical slice / slice | vertical slice / slice |
