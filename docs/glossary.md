# Glosario y guía de traducción

| Campo | Valor |
|---|---|
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | D-29 (documentación bilingüe); D-28 y D-30 (juego bilingüe) |

La documentación se escribe en español, que es la versión canónica, y cada documento tiene su traducción al inglés en `<nombre>.en.md` (D-29). Este glosario fija los términos para que todas las traducciones digan lo mismo.

## 1. Reglas de traducción

- **Archivo:** la traducción de `ruta/nombre.md` es `ruta/nombre.en.md`. No se modifica el original.
- **Nota inicial:** justo debajo del título va, separada por líneas en blanco:
  `> This is the English translation of [nombre.md](nombre.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).`
- **Fidelidad:** se traduce todo, sin añadir, quitar ni resumir. Se conservan los títulos, las tablas, las listas, el orden, el énfasis y los tachados.
- **Estilo:** inglés claro y natural, con frases cortas como el original.
- **No se traduce:**
  - los IDs (`D-##`, `FS-###`, `AC-###.#`, `ADR-###`, `P-##`, `H-##`, `DEC-##`, `R-##`, `CE-##`, `RK-##`, `G0`–`G3`, `E0`–`E7`, `A0`–`A3`, `S1`–`S5`);
  - los estados (`APROBADO`, `PROPUESTO`, `PENDIENTE`, `OBSOLETO`) y los tokens del contrato de salida;
  - los identificadores de modo, de visibilidad y de datos, las acciones del protocolo, los códigos de error, los códigos ISO de país, las rutas (`/tablero`), las rutas de archivo entre comillas invertidas, los bloques de código, las URL y las fórmulas. **Excepción:** los diagramas de texto (bloques `text`) sí se traducen, conservando su forma.
- **Enlaces:** un enlace Markdown a un documento que tiene traducción apunta a su `.en.md`. Excepciones: `roadmap/plan-de-arranque.md`, `Contexto/`, `LICENSE`, `DCO` y `LICENSES/CC-BY-SA-4.0.txt`. Los nombres de archivo entre comillas invertidas en el texto no cambian.
- **Tipografía:** «…» → “…”; coma decimal → punto («27,8 %» → «27.8%»); separador de miles → coma («1 798» → «1,798»); «3.ª» → «3rd»; fechas siempre en formato ISO (`2026-12-17`).
- **Personas:** para el creador y los jugadores se usa *they/them*.

## 2. Términos

### Proyecto y proceso

| Español | Inglés |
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

### Juego

| Español | Inglés |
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

Bloques: Latinoamérica → Latin America; Pacífico Norte → North Pacific; Europa occidental → Western Europe; Europa oriental → Eastern Europe; Asia oriental → East Asia; Medio Oriente → Middle East; África → Africa; Asia del Sur → South Asia. Países: nombre estándar en inglés.

### Arquitectura

| Español | Inglés |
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
