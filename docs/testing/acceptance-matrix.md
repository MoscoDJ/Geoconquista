# Matriz de aceptación

| Campo | Valor |
|---|---|
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | Criterios de aceptación de FS-001 a FS-020; [estrategia de pruebas](test-strategy.md); plan de arranque CE-09 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

Cada criterio de aceptación de las specs, con el nivel de prueba que lo cubre y la etapa en que se verifica. La lista se **genera** a partir de los documentos: si una spec añade o quita un criterio, la matriz se regenera, y la integración continua comprueba que no falta ninguno (`test-strategy.md` §3).

**Estado:** `Pendiente` hasta que exista la prueba; `En verde` cuando pasa, con el enlace a la prueba o al acta que lo demuestra.

110 criterios en 18 specs.

| ID | Spec | Criterio (resumen) | Nivel de prueba | Etapa | Estado |
|---|---|---|---|---|---|
| AC-001.1 | [gameplay/core-loop.md](../gameplay/core-loop.md) | con la misma semilla y la misma secuencia de comandos, la partida da exactamente el mismo resultado, dados inc… | Motor: escenarios | E4 | Pendiente |
| AC-001.2 | [gameplay/core-loop.md](../gameplay/core-loop.md) | un jugador que intenta reclutar y atacar en el mismo turno recibe un rechazo en la segunda acción. | Motor: escenarios | E4 | Pendiente |
| AC-001.3 | [gameplay/core-loop.md](../gameplay/core-loop.md) | un comando de lanzar dados fuera de turno, o de un jugador que no participa en el combate, se rechaza en el se… | Motor: escenarios | E4 | Pendiente |
| AC-001.4 | [gameplay/core-loop.md](../gameplay/core-loop.md) | un jugador con 3 cartas que roba una cuarta termina con 3 cartas, después de elegir cuál descarta. | Motor: escenarios | E4 | Pendiente |
| AC-001.5 | [gameplay/core-loop.md](../gameplay/core-loop.md) | jugar una carta en la fase 5 no impide hacer después la acción estratégica del mismo turno. | Motor: escenarios | E4 | Pendiente |
| AC-001.6 | [gameplay/core-loop.md](../gameplay/core-loop.md) | la vista pública y la de la consola muestran el número de cartas de cada jugador y nunca su contenido. | Motor: escenarios | E4 | Pendiente |
| AC-001.7 | [gameplay/core-loop.md](../gameplay/core-loop.md) | al robar de un mazo vacío con descartes, los descartes se barajan con la semilla y se roba del mazo nuevo; sin… | Motor: escenarios | E4 | Pendiente |
| AC-002.1 | [gameplay/board-and-map.md](../gameplay/board-and-map.md) | con la variante A, el recorrido tiene 32 casillas y cada uno de los 24 países aparece exactamente una vez. | Motor: escenarios | E4 | Pendiente |
| AC-002.2 | [gameplay/board-and-map.md](../gameplay/board-and-map.md) | una ficha en la casilla 30 que avanza 5 termina en la casilla 3. | Motor: escenarios | E4 | Pendiente |
| AC-002.3 | [gameplay/board-and-map.md](../gameplay/board-and-map.md) | pasar por la Salida no modifica la tesorería. | Motor: escenarios | E4 | Pendiente |
| AC-002.4 | [gameplay/board-and-map.md](../gameplay/board-and-map.md) | con la variante B, caer en un bloque sin países libres cobra el arancel al jugador con más países del bloque; … | Motor: escenarios | E4 | Pendiente |
| AC-002.5 | [gameplay/board-and-map.md](../gameplay/board-and-map.md) | caer en Hacienda, Migración, Mensajería o Verdad o Reto en el slice no cambia el estado de la partida, salvo l… | Motor: escenarios | E4 | Pendiente |
| AC-004.1 | [gameplay/economy.md](../gameplay/economy.md) | un jugador con 3 países, 4 tropas y 7 de efectivo cobra al inicio de su turno 10 + 15 − 4 = 21 y termina con 2… | Motor: escenarios | E4 | Pendiente |
| AC-004.2 | [gameplay/economy.md](../gameplay/economy.md) | un jugador con 0 de efectivo, 2 países y 14 tropas (8 en `BRA`, 6 en `ARG`) cobra 20 y debe 24 de mantenimient… | Motor: escenarios | E4 | Pendiente |
| AC-004.3 | [gameplay/economy.md](../gameplay/economy.md) | un jugador con 4 de efectivo y `BRA` (precio 20) cae en un país con arancel 10. Hipoteca `BRA` y recibe 10, pa… | Motor: escenarios | E4 | Pendiente |
| AC-004.4 | [gameplay/economy.md](../gameplay/economy.md) | un acuerdo que entregaría un país con tropas, sin autorizar su desmovilización, se rechaza sin cambiar nada. | Motor: escenarios | E4 | Pendiente |
| AC-004.5 | [gameplay/economy.md](../gameplay/economy.md) | un acuerdo que dejaría al vendedor sin países se rechaza. | Motor: escenarios | E4 | Pendiente |
| AC-004.6 | [gameplay/economy.md](../gameplay/economy.md) | un país comprado por comercio en el turno global $t$ con 4 jugadores no puede volver a comerciarse antes del t… | Motor: escenarios | E4 | Pendiente |
| AC-004.7 | [gameplay/economy.md](../gameplay/economy.md) | ninguna vista que no sea la del dueño contiene su efectivo exacto. | Motor: escenarios | E4 | Pendiente |
| AC-004.8 | [gameplay/economy.md](../gameplay/economy.md) | caer en un país hipotecado no cobra arancel; el dueño de un país hipotecado no recibe su ingreso por país. | Motor: escenarios | E4 | Pendiente |
| AC-004.9 | [gameplay/economy.md](../gameplay/economy.md) | un jugador con un bloque completo, uno de cuyos países está hipotecado, no puede reclutar con ese bloque hasta… | Motor: escenarios | E4 | Pendiente |
| AC-004.10 | [gameplay/economy.md](../gameplay/economy.md) | levantar la hipoteca de un país de precio 30 cuesta 17 (15 + 10 %, redondeando hacia arriba). | Motor: escenarios | E4 | Pendiente |
| AC-004.11 | [gameplay/economy.md](../gameplay/economy.md) | un jugador con 2 de efectivo y un solo país, ya hipotecado y con 3 tropas, debe 10 de arancel y nadie le compr… | Motor: escenarios | E4 | Pendiente |
| AC-004.12 | [gameplay/economy.md](../gameplay/economy.md) | en cualquier pago entre jugadores, lo que recibe el acreedor es igual a lo que paga el deudor. | Motor: escenarios | E4 | Pendiente |
| AC-005.1 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.md) | un jugador sin ningún bloque completo no puede reclutar. | Motor: escenarios | E4 | Pendiente |
| AC-005.2 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.md) | con 2 bloques completos, el máximo por turno es 4 tropas, y cada una va a un país del bloque que la generó. | Motor: escenarios | E4 | Pendiente |
| AC-005.3 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.md) | mover tropas a un país que no es vecino, o que no es propio, se rechaza. | Motor: escenarios | E4 | Pendiente |
| AC-005.4 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.md) | un país que pasa de 2 a 3 tropas cambia de banda «baja» a «media» en las vistas ajenas; uno que pasa de 3 a 4,… | Motor: escenarios | E4 | Pendiente |
| AC-005.5 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.md) | ninguna vista pública, de consola ni de otro jugador contiene la cifra exacta de tropas de un país, salvo la d… | Motor: escenarios | E4 | Pendiente |
| AC-005.6 | [gameplay/armies-and-fog-of-war.md](../gameplay/armies-and-fog-of-war.md) | al terminar el espionaje, la vista del espía vuelve a mostrar solo la banda. | Motor: escenarios | E4 | Pendiente |
| AC-006.1 | [gameplay/combat.md](../gameplay/combat.md) | N = 1 contra milicia. Dados 6 y 1: Ataque 7 > Defensa 3. Gana el atacante, sin bajas, y ocupa con 1 tropa. | Motor: escenarios | E4 | Pendiente |
| AC-006.2 | [gameplay/combat.md](../gameplay/combat.md) | N = 1 contra D = 5. Para las 36 combinaciones de dados gana el defensor; el atacante pierde su tropa y el defe… | Motor: escenarios | E4 | Pendiente |
| AC-006.3 | [gameplay/combat.md](../gameplay/combat.md) | N = 4 contra D = 3, con el defensor dueño de un país vecino. Dados 5 y 2: Ataque 9 > Defensa 6. El atacante no… | Motor: escenarios | E4 | Pendiente |
| AC-006.4 | [gameplay/combat.md](../gameplay/combat.md) | el mismo caso, sin países propios vecinos del defensor. El defensor pierde las 3 tropas. | Motor: escenarios | E4 | Pendiente |
| AC-006.5 | [gameplay/combat.md](../gameplay/combat.md) | el defensor tiene dos países vecinos propios, `DEU` y `FRA`. La retirada va a `DEU`. | Motor: escenarios | E4 | Pendiente |
| AC-006.6 | [gameplay/combat.md](../gameplay/combat.md) | N = 2 contra D = 4. Dados 1 y 6: Ataque 3, Defensa 11, diferencia 8. El atacante pierde 2 (todas las compromet… | Motor: escenarios | E4 | Pendiente |
| AC-006.7 | [gameplay/combat.md](../gameplay/combat.md) | en cualquier combate, tropas finales = tropas iniciales − bajas. Ninguna tropa se duplica al ocupar o al retir… | Motor: escenarios | E4 | Pendiente |
| AC-006.8 | [gameplay/combat.md](../gameplay/combat.md) | declarar un ataque contra un país sin dueño se rechaza. | Motor: escenarios | E4 | Pendiente |
| AC-006.9 | [gameplay/combat.md](../gameplay/combat.md) | tras cualquier combate, ninguna vista ajena contiene N, D ni las bajas exactas. | Motor: escenarios | E4 | Pendiente |
| AC-007.1 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | un jugador con 3 bloques completos al cierre de la ronda 6 que los conserva al cierre de la ronda 7 gana al ce… | Motor: escenarios | E4 | Pendiente |
| AC-007.2 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | con 4 jugadores, la partida termina al cerrar la ronda 12, y gana quien tiene más países. | Motor: escenarios | E4 | Pendiente |
| AC-007.3 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | un jugador que pierde su último país sin cartas queda eliminado sin solicitud de asilo. | Motor: escenarios | E4 | Pendiente |
| AC-007.4 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | un jugador con 1 carta que pierde su último país, y al que rechazan todos los demás jugadores, queda eliminado… | Motor: escenarios | E4 | Pendiente |
| AC-007.5 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | si el anfitrión acepta, la carta ofrecida pasa a su mano, y el asilado conserva su turno sin acción estratégic… | Motor: escenarios | E4 | Pendiente |
| AC-007.6 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | un asilado que compra un país libre deja de estar asilado y recupera la acción estratégica desde su siguiente … | Motor: escenarios | E4 | Pendiente |
| AC-007.7 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | un jugador que empieza con 0 países y todavía no ha comprado ninguno no está asilado ni puede ser eliminado. | Motor: escenarios | E4 | Pendiente |
| AC-007.8 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | la vista pública muestra quién acoge a quién, nunca qué cartas se entregaron. | Motor: escenarios | E4 | Pendiente |
| AC-007.9 | [gameplay/victory-and-endgame.md](../gameplay/victory-and-endgame.md) | ningún comando permite al anfitrión terminar un asilo. | Motor: escenarios | E4 | Pendiente |
| AC-009.1 | [product/localization.md](../product/localization.md) | con la misma semilla y los mismos comandos, una partida con sala en `es` y otra en `en` dan exactamente el mis… | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-009.2 | [product/localization.md](../product/localization.md) | un jugador con el móvil en `en` en una sala `es` ve sus textos privados en inglés, y el tablero sigue en españ… | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-009.3 | [product/localization.md](../product/localization.md) | la validación de contenido rechaza una carta, casilla o texto de interfaz sin entrada en español o en inglés, … | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-009.4 | [product/localization.md](../product/localization.md) | en una sala en inglés sin catálogo de narrador en inglés, el narrador dice la frase en español. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-009.5 | [product/localization.md](../product/localization.md) | ningún texto visible de la interfaz está escrito directamente en el código: una prueba recorre las pantallas y… | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-010.1 | [architecture/system-context.md](../architecture/system-context.md) | `packages/engine` no depende de ninguna biblioteca de red, disco, hilos ni reloj; una prueba de compilación lo… | Motor: compilación y propiedades | E4 | Pendiente |
| AC-010.2 | [architecture/system-context.md](../architecture/system-context.md) | con la misma semilla, el mismo contenido y la misma secuencia de comandos, el motor produce exactamente los mi… | Motor: compilación y propiedades | E4 | Pendiente |
| AC-010.3 | [architecture/system-context.md](../architecture/system-context.md) | el ejecutable del host arranca y sirve las tres pantallas sin acceder a Internet (ver FS-014). | Motor: compilación y propiedades | E4 | Pendiente |
| AC-011.1 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.md) | para cualquier estado, incluidos estados aleatorios de las pruebas por propiedades, `vista_jugador(i)` no cont… | Privacidad (propiedades) | E4 | Pendiente |
| AC-011.2 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.md) | `vista_consola` y `vista_publica` no contienen ninguna cifra exacta de tropas, ningún efectivo ni el orden de … | Privacidad (propiedades) | E4 | Pendiente |
| AC-011.3 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.md) | rankings, gráficos, avisos y el registro público se calculan solo con campos públicos; una prueba automática l… | Privacidad (propiedades) | E4 | Pendiente |
| AC-011.4 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.md) | para cada observador, dos historias con los mismos datos autorizados producen las mismas vistas. Se prueban se… | Privacidad (propiedades) | E4 | Pendiente |
| AC-011.5 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.md) | un mensaje que declara otro jugador u otro rol no cambia ni los permisos ni la vista; `/consola` sin emparejar… | Protocolo y servidor | E5 | Pendiente |
| AC-011.6 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.md) | `/tablero` solo se sirve con su rol desde `127.0.0.1`; desde otra IP se rechaza. | Protocolo y servidor | E5 | Pendiente |
| AC-011.7 | [architecture/authority-and-privacy.md](../architecture/authority-and-privacy.md) | los ajustes del anfitrión solo se aceptan desde una consola emparejada y fuera de una partida en curso. | Protocolo y servidor | E5 | Pendiente |
| AC-012.1 | [architecture/protocol.md](../architecture/protocol.md) | un duplicado con el mismo ID y los mismos parámetros devuelve el resultado guardado sin aplicarse otra vez, au… | Protocolo y servidor | E5 | Pendiente |
| AC-012.2 | [architecture/protocol.md](../architecture/protocol.md) | dos comandos concurrentes incompatibles no gastan dos veces el mismo efectivo, tropa o país. Tras reiniciar el… | Protocolo y servidor | E5 | Pendiente |
| AC-012.3 | [architecture/protocol.md](../architecture/protocol.md) | un móvil suspendido 5 minutos recupera su vista sincronizada en menos de 5 s al reactivarse, sin perder la ses… | Protocolo y servidor | E5 | Pendiente |
| AC-012.4 | [architecture/protocol.md](../architecture/protocol.md) | si caduca una conexión vieja de un dispositivo que ya abrió otra, el dispositivo sigue apareciendo conectado. | Protocolo y servidor | E5 | Pendiente |
| AC-012.5 | [architecture/protocol.md](../architecture/protocol.md) | con un comando pendiente o sin conexión, la pantalla bloquea acciones nuevas y lo indica; al reconectar, el co… | Protocolo y servidor | E5 | Pendiente |
| AC-012.6 | [architecture/protocol.md](../architecture/protocol.md) | una pantalla con otra versión de protocolo recibe `version_incompatible` y no puede enviar comandos. | Protocolo y servidor | E5 | Pendiente |
| AC-012.7 | [architecture/protocol.md](../architecture/protocol.md) | ningún mensaje de error contiene datos de visibilidad `propietario` o `partes_tratado` de otro jugador. | Protocolo y servidor | E5 | Pendiente |
| AC-012.8 | [architecture/protocol.md](../architecture/protocol.md) | cambiar un mensaje en `packages/protocol` sin regenerar los tipos hace fallar la integración continua. | Protocolo y servidor | E5 | Pendiente |
| AC-013.1 | [architecture/persistence.md](../architecture/persistence.md) | tras un corte de corriente se conserva todo comando confirmado, incluido el último. Un comando en vuelo puede … | Persistencia: corte de corriente manual | G2b | Pendiente |
| AC-013.2 | [architecture/persistence.md](../architecture/persistence.md) | una partida guardada con otras versiones de reglas o contenido se rechaza con un mensaje claro. | Persistencia | E5 | Pendiente |
| AC-013.3 | [architecture/persistence.md](../architecture/persistence.md) | reconstruir una partida desde cero con todos sus eventos da el mismo estado que recuperarla desde la última in… | Persistencia | E5 | Pendiente |
| AC-013.4 | [architecture/persistence.md](../architecture/persistence.md) | una base de datos que no pasa `integrity_check` se abre solo para lectura y el tablero lo indica. | Persistencia | E5 | Pendiente |
| AC-013.5 | [architecture/persistence.md](../architecture/persistence.md) | en la Pi 5 con SSD, el p99 del guardado por comando es ≤ 50 ms. | Persistencia: corte de corriente manual | G2b | Pendiente |
| AC-014.1 | [architecture/offline-lan.md](../architecture/offline-lan.md) | con la conexión a Internet y el DNS externo bloqueados, se crea, juega, guarda y reanuda una partida sin ningu… | Extremo a extremo | E5 | Pendiente |
| AC-014.2 | [architecture/offline-lan.md](../architecture/offline-lan.md) | en el modo 3, un Android con datos móviles activos se queda en el Wi-Fi de la Pi y mantiene la partida. | Dispositivos reales | G2b | Pendiente |
| AC-014.3 | [architecture/offline-lan.md](../architecture/offline-lan.md) | en los modos 2 y 3, el QR de la red Wi-Fi conecta un Android y un iPhone sin escribir la contraseña. | Dispositivos reales | G2b | Pendiente |
| AC-014.4 | [architecture/offline-lan.md](../architecture/offline-lan.md) | si el puerto del host no es accesible desde la red local, el tablero lo indica. | Extremo a extremo | E5 | Pendiente |
| AC-014.5 | [architecture/offline-lan.md](../architecture/offline-lan.md) | en el primer arranque sin redes conocidas, la Pi ofrece el modo 3 y la tablet puede configurarla desde la cons… | Dispositivos reales | G2b | Pendiente |
| AC-015.1 | [architecture/deployment.md](../architecture/deployment.md) | el host arranca como servicio tras encender la Pi y el tablero aparece a pantalla completa sin intervención. | Despliegue en la Pi | G2b / E7 | Pendiente |
| AC-015.2 | [architecture/deployment.md](../architecture/deployment.md) | tras un fallo del proceso, el servicio lo reinicia y las pantallas se reconectan solas. | Despliegue en la Pi | G2b / E7 | Pendiente |
| AC-015.3 | [architecture/deployment.md](../architecture/deployment.md) | actualizar el ejecutable conserva las partidas guardadas. | Despliegue en la Pi | G2b / E7 | Pendiente |
| AC-015.4 | [architecture/deployment.md](../architecture/deployment.md) | el ejecutable para ARM de 64 bits funciona en la Pi 5 con Raspberry Pi OS de 64 bits. | Despliegue en la Pi | G2b / E7 | Pendiente |
| AC-016.1 | [ux/lobby.md](../ux/lobby.md) | el QR solo deja elegir asientos libres; un color ocupado no se puede elegir. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-016.2 | [ux/lobby.md](../ux/lobby.md) | la consola no puede empezar con menos de 3 o más de 6 jugadores, ni si alguno no aceptó el modo. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-016.3 | [ux/lobby.md](../ux/lobby.md) | en el modo de red 3, el móvil muestra el aviso de que las otras apps no tendrán Internet antes de aceptar. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-016.4 | [ux/lobby.md](../ux/lobby.md) | al reanudar, un asiento solo se recupera con su PIN o desde el dispositivo que lo tenía. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-016.5 | [ux/lobby.md](../ux/lobby.md) | todos los textos del lobby existen en español e inglés (FS-009). | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-017.1 | [ux/public-display.md](../ux/public-display.md) | en la pantalla real, a 2 m, cuatro personas identifican en menos de 5 s de quién es el turno, de quién es cada… | Sesión con personas a 2 m | E5 | Pendiente |
| AC-017.2 | [ux/public-display.md](../ux/public-display.md) | el tablero nunca muestra efectivo, tropas exactas ni contenido de cartas, en ninguna animación ni pantalla (FS… | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-017.3 | [ux/public-display.md](../ux/public-display.md) | los dados que muestra el tablero son siempre los mismos que muestra la tablet y los que decidió el host. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-017.4 | [ux/public-display.md](../ux/public-display.md) | las animaciones no bloquean la partida: si llegan varios eventos seguidos, se muestran en orden sin perder nin… | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-017.5 | [ux/public-display.md](../ux/public-display.md) | el tablero se ve correctamente en 1920×1080 y en 3840×2160. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-018.1 | [ux/admin-tablet.md](../ux/admin-tablet.md) | la consola no recibe ni muestra efectivo, tropas exactas ni cartas de nadie (AC-011.2). | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-018.2 | [ux/admin-tablet.md](../ux/admin-tablet.md) | «Lanzar por un jugador» solo aparece tras 15 s sin lanzar, solo para el jugador al que le toca, y queda en el … | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-018.3 | [ux/admin-tablet.md](../ux/admin-tablet.md) | los dados de la consola son los mismos que los del tablero y los que decidió el host. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-018.4 | [ux/admin-tablet.md](../ux/admin-tablet.md) | la pantalla de la tablet no se apaga mientras la app está abierta (comprobado en S1). | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-018.5 | [ux/admin-tablet.md](../ux/admin-tablet.md) | los ajustes del anfitrión no se pueden abrir durante una partida en curso. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-019.1 | [ux/player-mobile.md](../ux/player-mobile.md) | el móvil solo muestra las acciones que el motor permite en ese momento; las demás no aparecen. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-019.2 | [ux/player-mobile.md](../ux/player-mobile.md) | ninguna acción se aplica sin un resumen y una confirmación del jugador. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-019.3 | [ux/player-mobile.md](../ux/player-mobile.md) | con un comando pendiente o sin conexión, la pantalla lo indica y bloquea acciones nuevas (AC-012.5). | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-019.4 | [ux/player-mobile.md](../ux/player-mobile.md) | el móvil no emite sonido; solo vibra al lanzar y al empezar el turno del jugador. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-019.5 | [ux/player-mobile.md](../ux/player-mobile.md) | durante una liquidación, el jugador no puede hacer nada más hasta pagar o declararse en quiebra. | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-019.6 | [ux/player-mobile.md](../ux/player-mobile.md) | la vista del móvil de un jugador nunca contiene datos privados de otro (AC-011.1). | Pantallas y extremo a extremo | E5 | Pendiente |
| AC-020.1 | [content/card-catalog-and-governance.md](../content/card-catalog-and-governance.md) | el validador rechaza en la integración continua y al arrancar cualquier carta sin modo, sin `estado_editorial`… | Contenido | E4 | Pendiente |
| AC-020.2 | [content/card-catalog-and-governance.md](../content/card-catalog-and-governance.md) | en cada modo, la partida solo carga y roba cartas clasificadas para ese modo. | Contenido | E4 | Pendiente |
| AC-020.3 | [content/card-catalog-and-governance.md](../content/card-catalog-and-governance.md) | con la misma semilla, el orden de cada mazo es el mismo; al agotarse, los descartes se barajan con el mismo ge… | Contenido | E4 | Pendiente |
| AC-020.4 | [content/card-catalog-and-governance.md](../content/card-catalog-and-governance.md) | el orden de los mazos no aparece en ninguna vista (AC-011.2). | Contenido | E4 | Pendiente |
