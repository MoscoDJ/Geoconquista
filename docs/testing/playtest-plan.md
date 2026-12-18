# Plan de sesiones con personas

| Campo | Valor |
|---|---|
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | D-01 (sin prototipo en papel: las sesiones digitales son la primera prueba con personas); plan de arranque CE-01 a CE-09, §8.3 y fila E5; `templates/session-report.md` |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Para qué

El simulador mide ritmo y balance; solo las personas dicen si el juego **divierte**, si la negociación funciona y si el móvil estorba. Estas sesiones son la primera prueba con personas del proyecto (D-01).

## 2. Sesiones

| Sesión | Cuándo | Dónde | Jugadores | Objetivo |
|---|---|---|---|---|
| **Pruebas internas** | Durante E5, en cuanto se pueda jugar una partida completa | Laptop, red de casa | 3–4, amigos y familia | Encontrar fallos y momentos confusos |
| **Sesiones del slice** (al menos 3) | E5 | Laptop o Pi, red de casa | 4, con al menos 2 que no conozcan el juego | Medir CE-01, 02, 03 y 08 |
| **Sesión de aceptación** | Cierre de E5 | **Pi 5 real, modo sin conexión** | 4 | Cerrar E5: CE-04 a CE-07 con el hardware y la red reales |
| **Sesiones del MVP** | E6 | Pi 5 | 3, 4, 5 y 6 | Partidas completas con todas las reglas y modos |

## 3. Cómo se prepara

- Versión del juego, de las reglas y del contenido anotadas; semilla anotada para poder reproducir la partida.
- El modo de red y los dispositivos, anotados.
- Una persona **facilita**: explica lo mínimo, observa y toma notas. No ayuda a jugar salvo que alguien se bloquee, y lo anota.
- El host guarda automáticamente el **registro de tiempos**: duración de cada turno y de la partida, ronda del primer bloque y del primer ataque.

## 4. Qué se mide

| Criterio | Meta | Cómo |
|---|---|---|
| CE-01 Duración | 90–120 min con 3–4 jugadores | Registro del host |
| CE-02 Turno sin negociación | Media de 60–90 s o menos | Registro del host |
| CE-03 Uso del móvil | Menos del 30 % siente que miró el móvil más de lo que quería | Encuesta |
| CE-06 Unirse | Menos de 60 s desde el QR hasta el lobby | Cronómetro del facilitador |
| CE-08 Agencia | Nadie más de 2 rondas sin decisiones significativas | Observación |
| Comprensión | Tras 3 rondas, un jugador nuevo explica su situación, sus bloques y las amenazas vecinas | Pregunta del facilitador |

## 5. Encuesta al terminar

Cinco preguntas cortas, en el móvil de cada jugador:

1. ¿Te divertiste? (1–5)
2. ¿Miraste el móvil más de lo que querías? (sí/no)
3. ¿Hubo algún momento en que no supieras qué hacer?
4. ¿Qué fue lo mejor y lo peor?
5. ¿Volverías a jugar?

## 6. Después de cada sesión

- Se llena un **acta** con la plantilla `templates/session-report.md`.
- Cada cambio propuesto se clasifica: **cifra** (se ajusta en `parameters.md` sin volver a G1), **regla** (vuelve a G1) o **pantalla** (actualiza el documento de UX).
- Ningún cambio se programa sin pasar antes por su documento (`AGENTS.md` §1).
