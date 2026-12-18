# Móvil del jugador

| Campo | Valor |
|---|---|
| ID | FS-019 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | Visión (pilares 1 y 2, CE-03); FS-001 a FS-009; FS-011 §5–§7; FS-012 §4 y §8; audio-direction §1 (móviles en silencio); D-13, D-22, D-24 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Principios

- **El móvil se mira poco** (CE-03: menos del 30 % siente que lo miró más de lo que quería). Muestra solo lo que el jugador necesita **ahora**.
- **Es privado:** aquí están el efectivo, las tropas y las cartas del jugador. Nada de eso se ve en otra pantalla.
- **En silencio:** solo una vibración breve al lanzar los dados y cuando le toca (`audio-direction.md` §1).
- **Una mano:** botones grandes, en la mitad inferior.

## 2. Estructura

Una pantalla principal, **«Ahora»**, y tres pestañas de consulta.

| Pestaña | Contenido |
|---|---|
| **Ahora** | Lo que el jugador puede hacer en este momento (§3). Si no le toca, lo que está pasando y lo que espera de él |
| **Mis países** | Sus países con tropas exactas, hipotecas, bloques y su progreso (2/3), y si recluta |
| **Cartas** | Su mano (máximo 3), con el texto de cada carta y si se puede jugar ahora |
| **Mapa** | El mapa público con sus tropas exactas encima de sus países; el resto, solo bandas |

En la parte superior, siempre: su color y símbolo, su **efectivo** y el estado de conexión.

## 3. «Ahora», fase a fase (FS-001 §2)

| Momento | Qué ve y qué hace |
|---|---|
| **No es su turno** | Quién juega y qué hace. Se habilitan las respuestas que le tocan: ofertas comerciales, solicitudes de asilo y, si le atacan, **deslizar para defender** |
| **Fase 1, ingreso** | Un resumen: «+25 de ingreso, −4 de mantenimiento». Si alguna tropa se disolvió por falta de dinero, se lo dice |
| **Fase 2, dados** | **Deslizar hacia arriba** para lanzar (S1). Vibra al lanzar y muestra «Lanzando…» hasta que caen en la tablet |
| **Fase 4, casilla** | País libre: **Comprar** o **No comprar**, con el precio y su efectivo. País ajeno: el arancel que paga. Casilla de Correo: la carta robada. Si tiene que pagar y no le alcanza: **liquidación** (§4) |
| **Fase 5, acciones** | Botones de lo disponible: **Comerciar**, **Jugar carta**, **Hipotecar**, y la **acción estratégica** (Reclutar, Mover o Atacar). Lo que no se puede hacer no aparece |
| **Fase 6, cierre** | **Terminar turno** |

**Flujos de la acción estratégica:**

- **Reclutar:** elige bloque completo y reparte hasta 2 tropas por bloque entre sus países; ve el coste antes de confirmar.
- **Mover:** elige origen, destino vecino y cuántas tropas.
- **Atacar:** elige origen y destino vecino, y cuántas tropas compromete (N, en secreto). Antes de los dados puede **desistir**. Después, desliza para lanzar su dado.

Toda acción muestra un **resumen y pide confirmar**; mientras el host responde, la pantalla muestra «Enviando…» y bloquea otras acciones (FS-012 §8).

## 4. Liquidación (no alcanza para pagar)

Cuando el jugador debe pagar a otro y no tiene efectivo suficiente (FS-004 §5–§6):

1. El móvil muestra cuánto falta y bloquea todo lo demás.
2. Opciones: **hipotecar** países (con el importe que da cada uno) y **ofrecer una venta de emergencia** a otro jugador.
3. Cuando el efectivo alcanza, se paga solo.
4. Si ya no hay nada que hipotecar y nadie acepta comprar, el móvil muestra **Declararse en quiebra** con lo que implica, y el jugador confirma.

## 5. Ofertas y asilo

- **Comerciar:** elige con quién, qué países da y recibe, y cuánto dinero. El otro jugador recibe la oferta en su móvil y la acepta o la rechaza. Si falla, el error es genérico (FS-012 §6).
- **Pedir asilo** (FS-007 §3): al perder su último país, el móvil muestra a qué jugadores puede pedírselo y qué cartas ofrece. Quien recibe la solicitud ve las cartas ofrecidas y responde **Acoger** o **Rechazar**.

## 6. Privacidad en la mesa

El efectivo y las tropas se ven en pantalla, pero otros pueden mirar el móvil de reojo. Un ajuste **«modo discreto»**, desactivado por defecto, oculta las cifras hasta que el jugador mantiene pulsado un botón (D-37).

## 7. Criterios de aceptación

- **AC-019.1:** el móvil solo muestra las acciones que el motor permite en ese momento; las demás no aparecen.
- **AC-019.2:** ninguna acción se aplica sin un resumen y una confirmación del jugador.
- **AC-019.3:** con un comando pendiente o sin conexión, la pantalla lo indica y bloquea acciones nuevas (AC-012.5).
- **AC-019.4:** el móvil no emite sonido; solo vibra al lanzar y al empezar el turno del jugador.
- **AC-019.5:** durante una liquidación, el jugador no puede hacer nada más hasta pagar o declararse en quiebra.
- **AC-019.6:** la vista del móvil de un jugador nunca contiene datos privados de otro (AC-011.1).

## 8. Preguntas para el creador

1. ~~¿Estructura?~~ Aprobada (D-37).
2. ~~¿Modo discreto?~~ Sí, desactivado por defecto (D-37).
