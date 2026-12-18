# Lobby: crear, unirse y empezar

| Campo | Valor |
|---|---|
| ID | FS-016 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | FS-001 §1 (preparación); FS-009 (idiomas); FS-011 §2–§3 (roles, PIN, emparejamiento); FS-014 (modos de red, QR); D-36 (slice y contrapartida del modo 3); plan de arranque AC-TOD-01 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Pantalla de inicio (tablero)

Al arrancar el host, el tablero muestra:

- **Nueva partida** y, si las hay, **partidas guardadas** para reanudar.
- El **código de emparejamiento** de la consola y la dirección del host, en grande.
- El **modo de red** activo; en los modos 2 y 3, también el QR de la red Wi-Fi (FS-014 §3).
- Un aviso si el puerto del host no es accesible desde la red (AC-014.4).

Las acciones de esta pantalla se hacen **desde la consola**. El tablero solo muestra.

## 2. Emparejar la consola

1. Se abre la app en la tablet; pide la dirección del host (la recuerda de la vez anterior).
2. La consola pide el código de emparejamiento y la persona lo escribe.
3. Ya emparejada, la consola muestra: **Nueva partida**, **Reanudar** y **Ajustes del anfitrión** (FS-014 §6).

## 3. Crear la sala (consola)

| Opción | Valores en el slice | Por defecto |
|---|---|---|
| Idioma de la sala (FS-009) | Español, inglés | Español |
| Modo de juego | Solo `familiar_u18` en el slice (D-36) | `familiar_u18` |
| Variante del recorrido (FS-002) | La que fije el simulador en E4 | — |

Al crear la sala, el tablero pasa a la **sala de espera**: el QR para unirse en grande, la dirección escrita debajo y la lista de asientos.

## 4. Unirse (móvil)

1. El jugador escanea el QR. Si está en modo 3, el tablero recuerda que primero hay que unirse a la red Wi-Fi.
2. Elige **idioma** (por defecto, el del navegador; FS-009 §3).
3. Escribe su **nombre** (máximo 16 caracteres).
4. Elige un **color** libre. Cada color va con su símbolo y su nombre de potencia (§6).
5. Crea un **PIN de 4 dígitos**, que necesitará si cambia de móvil (FS-011 §3).
6. **Acepta el modo de juego**: el móvil muestra qué tipo de contenido tiene la partida y el jugador lo acepta (AC-TOD-01). En modo de red 3, también avisa de que sus otras apps no tendrán Internet mientras juegue (D-36).

El asiento aparece en el tablero con el color, el símbolo y el nombre. Un jugador puede cambiar de color mientras no haya empezado la partida.

## 5. Empezar

- La consola muestra **Empezar** cuando hay entre 3 y 6 jugadores y todos aceptaron el modo.
- El host sortea el orden de asiento y lo muestra en el tablero con una animación breve.
- Cada jugador recibe en su móvil su efectivo inicial (privado).

## 6. Colores y potencias

Los colores y símbolos de `assets/art-direction.md` §3. El narrador nombra a cada jugador por su potencia, porque las voces se generan antes (D-17); en pantalla se ve también el nombre que eligió el jugador.

| Color | Símbolo | Potencia (es) | Potencia (en) |
|---|---|---|---|
| `#E69F00` | Círculo | El Terremoto | Earthquake |
| `#56B4E9` | Triángulo | El Tsunami | Tsunami |
| `#009E73` | Cuadrado | El Tornado | Tornado |
| `#F0E442` | Estrella | El Rayo | Lightning |
| `#D55E00` | Rombo | El Volcán | Volcano |
| `#CC79A7` | Hexágono | El Huracán | Hurricane |

Las potencias son **desastres naturales** (D-39): fuerzas que arrasan el mapa sin parecerse a ningún país. El narrador dice, por ejemplo, «El Huracán conquista Brasil».

## 7. Reanudar una partida guardada

1. En la consola, **Reanudar** muestra las partidas guardadas con su fecha, jugadores y ronda.
2. El tablero muestra el QR. Cada jugador entra y **reclama su asiento con su PIN**. Si reconecta desde el mismo móvil de antes, entra solo.
3. Cuando todos los asientos están ocupados, la consola muestra **Continuar**.

## 8. Criterios de aceptación

- **AC-016.1:** el QR solo deja elegir asientos libres; un color ocupado no se puede elegir.
- **AC-016.2:** la consola no puede empezar con menos de 3 o más de 6 jugadores, ni si alguno no aceptó el modo.
- **AC-016.3:** en el modo de red 3, el móvil muestra el aviso de que las otras apps no tendrán Internet antes de aceptar.
- **AC-016.4:** al reanudar, un asiento solo se recupera con su PIN o desde el dispositivo que lo tenía.
- **AC-016.5:** todos los textos del lobby existen en español e inglés (FS-009).

## 9. Preguntas para el creador

1. ~~¿Nombres de las potencias?~~ Desastres naturales (D-39).
2. ~~¿Nombre del jugador libre?~~ Sí, con un máximo de 16 caracteres (D-37).
