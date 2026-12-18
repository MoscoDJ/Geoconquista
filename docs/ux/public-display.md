# Tablero público

| Campo | Valor |
|---|---|
| ID | FS-017 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | Dirección de arte A (D-11, D-16, D-19); dirección de audio (D-17, D-18, D-21, D-23); FS-001 a FS-008; FS-011 §6–§7 (vista pública y revelaciones); plan de arranque AC-UX-02 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Para qué sirve

Es la pantalla que mira toda la mesa: dice **de quién es el turno, qué está pasando y quién domina el mapa**, y pone el espectáculo y el sonido. Se lee a **2 metros** (AC-UX-02). Nunca muestra un dato privado (FS-011).

## 2. Composición (16:9)

```text
┌──────────────────────────────────────────────────────────────────────┐
│ RONDA 4/12      TURNO: ● El Terremoto (Ana) — Acciones        ⏸ ⚠︎     │
│ ┌──────────────────────────────────────────────────────────────────┐ │
│ │ □ □ □ ▣ □ □ □ □ □ □ □ □   ← recorrido (32 casillas) alrededor →  │ │
│ │ □                                                              □ │ │
│ │ □             MAPA ESTILIZADO (D-16)                           □ │ │
│ │ □     colores y símbolos de dueño, bloques, bandas,            □ │ │
│ │ □     hipotecas, asilados                                      □ │ │
│ │ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ □ │ │
│ └──────────────────────────────────────────────────────────────────┘ │
│ ● Ana 6 países · 2 bloques · 40/turno · 🂠2  ▲ Beto …  ■ Carla …  ★ … │
│ Último: Carla espió Alemania · Beto compró Japón                     │
└──────────────────────────────────────────────────────────────────────┘
```

| Zona | Contenido |
|---|---|
| **Barra superior** | Ronda actual y límite; de quién es el turno (color, símbolo, potencia y nombre) y en qué fase está (FS-001 §2); indicadores de pausa y de problemas de conexión |
| **Mapa y recorrido** | Composición aprobada en D-19: mesa de guerra generada, mapa vectorial con colores planos y recorrido de casillas alrededor (FS-002) |
| **Franja de jugadores** | Por jugador: color, símbolo, nombre, países, bloques completos, ingreso territorial base, número de cartas, y si está asilado o eliminado. Nunca efectivo ni tropas |
| **Último suceso** | Las dos o tres últimas acciones públicas, del registro público |

## 3. Qué se ve en el mapa

Codificación de `assets/art-direction.md` §2:

| Información | Cómo se ve |
|---|---|
| Dueño | Relleno con el color del jugador y su símbolo en el centro; los países libres, en tono pergamino |
| Bloque completo | Contorno común que se enciende con el color del dueño |
| Banda de amenaza | 0 a 3 marcas bajo el símbolo (milicia, baja, media, alta); nunca un número |
| Hipotecado | El país se ve apagado, con un sello de hipoteca |
| Asilado | El icono del asilado sobre el país de su anfitrión (FS-007 §3.4) |
| País sin dueño en el recorrido | Casilla en tono neutro; con dueño, en su color |

## 4. Momentos destacados

Cada evento público tiene su animación breve y su sonido (`audio-direction.md` §3). Mientras dura, el tablero no acepta otra animación encima; las siguientes esperan en cola.

| Evento | Qué muestra | Duración orientativa |
|---|---|---|
| Lanzar los dados | Los dados caen (los mismos valores que en la tablet) y la ficha avanza | 2–3 s |
| Compra | El país se rellena del color del comprador | 1 s |
| Bloque completo | El contorno se enciende y suena la fanfarria | 2 s |
| Declaración de ataque | Flecha del origen al destino, sonido de ataque (D-23) | 1,5 s |
| Combate | Los dos dados, el resultado y, si la hay, la retirada | 3 s |
| Conquista | El país cambia de color con el sonido de conquista (D-23) | 2 s |
| Espionaje | Un foco sobre el país espiado, sin cifra | 1,5 s |
| Hipoteca, venta de emergencia, quiebra | Sello o aviso sobre el país y en «Último suceso» | 1–2 s |
| Asilo | Aviso de solicitud; si se acepta, el asilado se mueve al país de su anfitrión | 2 s |
| Fin de partida | Pantalla de resultados con el ganador y estadísticas públicas | — |

El narrador anuncia los eventos principales con frases pregeneradas (D-17).

## 5. Pausa y problemas

- **En pausa:** el tablero se oscurece y muestra «Partida en pausa».
- **Un jugador desconectado:** su recuadro en la franja de jugadores muestra un aviso, pero la partida sigue. Si es su turno, la consola puede lanzar los dados en su lugar (FS-001 §3).
- **El host pierde la base de datos o no puede guardar:** aviso a pantalla completa y la partida se pausa (FS-013).

## 6. Audio

El sonido sale del tablero (`audio-direction.md` §1). Música híbrida por capas según la fase de la partida (D-18), efectos por evento y narrador. Controles de volumen de música, efectos y voz en los ajustes del anfitrión.

## 7. Criterios de aceptación

- **AC-017.1** (antes AC-UX-02): en la pantalla real, a 2 m, cuatro personas identifican en menos de 5 s de quién es el turno, de quién es cada país, qué bloques están completos y qué bandas de amenaza hay. Todo color va acompañado de su símbolo.
- **AC-017.2:** el tablero nunca muestra efectivo, tropas exactas ni contenido de cartas, en ninguna animación ni pantalla (FS-011, AC-011.2).
- **AC-017.3:** los dados que muestra el tablero son siempre los mismos que muestra la tablet y los que decidió el host.
- **AC-017.4:** las animaciones no bloquean la partida: si llegan varios eventos seguidos, se muestran en orden sin perder ninguno.
- **AC-017.5:** el tablero se ve correctamente en 1920×1080 y en 3840×2160.

## 8. Preguntas para el creador

1. ~~¿Composición?~~ Aprobada (D-37).
2. ~~¿Ranking durante la partida?~~ Solo al final (D-37).
