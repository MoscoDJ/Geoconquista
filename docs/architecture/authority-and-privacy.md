# Autoridad y privacidad

| Campo | Valor |
|---|---|
| ID | FS-011 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | Plan de arranque §6.3 (autoridad, visibilidad, matriz de revelaciones, identidad) y DEC-06; reglas v0 FS-001 a FS-008; D-07, D-22, D-24, D-34; ADR-001 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Alcance de la protección

- **Se protege** contra lo que una pantalla puede ver o pedir: ningún jugador, ni la consola, ni el tablero reciben datos privados ajenos, y un cliente manipulado no obtiene permisos ni secretos.
- **No se protege** contra el dueño del host, que puede leer la base de datos, ni contra quien intercepte la red: la conexión es HTTP sin cifrar en una red local de confianza (ADR-001).
- Es un juego entre amigos: la protección evita trampas triviales, no ataques expertos.

## 2. Roles

| Rol | Quién | Cómo obtiene el rol |
|---|---|---|
| **Jugador** | Cada persona con su móvil; ocupa un **asiento** | Entra por el QR, elige nombre y color, y crea un PIN de 4 dígitos |
| **Consola** | La tablet, sea quien sea quien la use | Se empareja con un **código de un solo uso** que el tablero muestra al crear la sala |
| **Tablero** | La pantalla pública en el host | Solo desde `127.0.0.1`, en el propio host |
| **Anfitrión** | Quien configura el host: red, idioma, partidas guardadas | Desde una consola emparejada, y solo fuera de una partida (D-34) |

## 3. Identidad y sesiones

- Al unirse o emparejarse, el host entrega un **token de sesión** que el dispositivo guarda (`localStorage`).
- **Mismo dispositivo:** al reconectar envía su token y recupera su asiento sin hacer nada.
- **Otro dispositivo** (por ejemplo, si se acabó la batería): el jugador elige su asiento, escribe su PIN y la consola lo confirma. La sesión anterior queda **revocada en el acto**.
- **PIN:** como máximo 5 intentos fallidos; después, ese asiento queda bloqueado 60 segundos.
- El QR solo permite **pedir** un asiento libre; nunca da el asiento de otro ni el rol de consola.
- Si se pierde la consola, se empareja otra tablet con un código nuevo, que el tablero muestra a petición. La consola anterior queda revocada.

## 4. Autoridad

- Solo el motor del host cambia el estado. Las pantallas **envían comandos**, nunca estados.
- **El servidor obtiene el rol y el jugador de la sesión**, nunca de campos del mensaje.
- Una **cola por partida** procesa los comandos de uno en uno. El motor valida fase, turno, recursos y objetivo antes de guardar nada.
- Los **dados** los genera el motor con su generador con semilla (D-08, D-13). El gesto de lanzar solo dispara el comando.

## 5. Niveles de visibilidad

| Nivel | Quién lo ve | Ejemplos |
|---|---|---|
| `público` | Tablero, consola y todos los jugadores | Países y dueños, hipotecas, bandas de amenaza, dados, número de cartas en mano |
| `propietario` | Solo el jugador dueño del dato | Efectivo exacto, tropas exactas por país, cartas en la mano, cifra espiada |
| `partes_tratado` | Solo los firmantes | Dinero de un acuerdo comercial o de una venta de emergencia; cartas ofrecidas a cambio de asilo |
| `sistema` | Nadie fuera del host | Semilla, orden de los mazos, estado completo, registro completo |

La consola **no** tiene un nivel propio: ve lo mismo que el tablero (DEC-06).

## 6. Proyecciones

- Cada pantalla recibe una **vista** calculada por el motor: `vista_publica`, `vista_consola` y `vista_jugador(i)`. Son funciones puras y se prueban aisladas.
- **El host nunca envía el estado completo** a ninguna pantalla.
- Los datos públicos y los privados son **tipos distintos** en el motor: por ejemplo, el país visto por el público solo tiene banda de amenaza, y el país visto por su dueño tiene además sus tropas. Así, el compilador impide meter una cifra privada en la vista pública (ADR-001).
- El registro público y los registros privados se generan por separado. Rankings, gráficos y avisos públicos solo usan campos públicos.

## 7. Matriz de revelaciones

Qué se publica de cada acción de las reglas v0, y qué inferencias se aceptan como parte del diseño.

| Acción | Público (tablero, consola, todos) | Solo los implicados | Inferencia aceptada |
|---|---|---|---|
| Ingreso y mantenimiento (FS-004 §2) | Ingreso territorial base | El dueño: desglose y efectivo | Ninguna, salvo que cambie una banda por desmovilización forzosa |
| Compra (FS-004 §3) | País comprado y su precio (fijo) | El comprador: nuevo efectivo | Que tenía al menos el precio |
| Arancel (FS-004 §4) | Quién pagó a quién y cuánto (importe fijo), o que se perdonó | — | Que pudo pagarlo, con o sin hipoteca |
| Hipoteca (FS-004 §5.1) | País hipotecado o liberado; importes fijos | — | Puede ser voluntaria, así que no prueba falta de efectivo |
| Venta de emergencia (FS-004 §5.2) | País que cambia de dueño y que fue una venta de emergencia | Los firmantes: el dinero | Que el vendedor no tenía para pagar |
| Quiebra (FS-004 §6) | La quiebra, los países que pasan al acreedor | El acreedor: el efectivo recibido | El acreedor conoce el saldo exacto del deudor en ese momento |
| Comercio (FS-004 §7) | Países que cambian de dueño y que hubo acuerdo | Los firmantes: el dinero | Ninguna sobre saldos; un error de oferta es genérico |
| Reclutar, mover, desmovilizar (FS-005) | Solo los cambios de banda | El dueño: tropas exactas y nuevo efectivo | Un cambio de banda acota el rango de tropas (intencional) |
| Combate (FS-006 §5) | Origen, destino, dados, vencedor, país de retirada y nuevas bandas | Cada bando: sus bajas y tropas restantes | Ganar con dados públicos acota N − D; una retirada revela D ≥ 3; su ausencia sin cerco, D ≤ 2 |
| Espionaje (FS-005 §4) | Quién espió y qué país | El espía: la cifra exacta, hasta el inicio de su siguiente turno | El dueño sabe que ese país fue espiado |
| Robar o descartar carta (FS-001 §4) | Que robó o descartó, y cuántas cartas tiene | El dueño: cuáles | Ninguna |
| Asilo (FS-007 §3) | Quién pide asilo, a quién, si se acepta y dónde vive el asilado | Los dos: las cartas ofrecidas | Ninguna |
| Eliminación (FS-007 §3.7) | Que el jugador queda eliminado | — | Que no tenía cartas, o que nadie lo acogió |

**Límite de la matriz:** describe qué se publica, pero no demuestra por sí sola que no haya inferencias nuevas al combinar varios mensajes. Las pruebas de AC-011.4 combinan historias completas por observador.

## 8. Criterios de aceptación

- **AC-011.1** (antes AC-PRIV-01): para cualquier estado, incluidos estados aleatorios de las pruebas por propiedades, `vista_jugador(i)` no contiene el efectivo exacto, las tropas exactas ni las cartas de ningún otro jugador, salvo la cifra que un espionaje vigente revela a `i`.
- **AC-011.2** (antes AC-PRIV-02): `vista_consola` y `vista_publica` no contienen ninguna cifra exacta de tropas, ningún efectivo ni el orden de los mazos.
- **AC-011.3** (antes AC-PRIV-03): rankings, gráficos, avisos y el registro público se calculan solo con campos públicos; una prueba automática lo verifica.
- **AC-011.4** (antes AC-PRIV-04): para cada observador, dos historias con los mismos datos autorizados producen las mismas vistas. Se prueban secuencias completas, entre ellas: hipoteca → arancel → quiebra; ingreso con desmovilización forzosa; espionaje vencido; asilo con cartas ofrecidas.
- **AC-011.5** (antes AC-AUTH-01): un mensaje que declara otro jugador u otro rol no cambia ni los permisos ni la vista; `/consola` sin emparejar no recibe controles; el QR no permite ocupar un asiento ocupado; tras 5 PIN fallidos el asiento se bloquea 60 s; el dispositivo sustituido pierde el acceso en el acto.
- **AC-011.6:** `/tablero` solo se sirve con su rol desde `127.0.0.1`; desde otra IP se rechaza.
- **AC-011.7:** los ajustes del anfitrión solo se aceptan desde una consola emparejada y fuera de una partida en curso.
