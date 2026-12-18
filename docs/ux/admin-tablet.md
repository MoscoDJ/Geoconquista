# Consola de mesa (tablet)

| Campo | Valor |
|---|---|
| ID | FS-018 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | Plan de arranque DEC-06; FS-001 §3 y §5; D-08, D-13 y D-22 (dados y lanzar por un jugador); FS-011 (roles); FS-014 §6 (ajustes del anfitrión); resultados de S1 (app, pantalla encendida) |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Para qué sirve

La tablet está en el **centro de la mesa**. Es donde **caen los dados** y desde donde se controla la partida. La puede usar cualquiera y **no ve ningún secreto**: muestra lo mismo que el tablero, más unos pocos controles de mesa (DEC-06). Nunca tiene comandos del tipo «dar dinero».

## 2. Durante la partida

```text
┌──────────────────────────────────────────────┐
│ ● El Terremoto (Ana) · Dados         ⏸  ⚙︎   │
│                                              │
│                 ┌────┐  ┌────┐               │
│                 │ ⚂  │  │ ⚄  │   ← zona de   │
│                 └────┘  └────┘     dados     │
│                                              │
│        Ana sacó 8 → Alemania                 │
│                                              │
│  [ Lanzar por Ana ]   (tras 15 s sin lanzar) │
│  ──────────────────────────────────────────  │
│  Minimapa público · último suceso            │
└──────────────────────────────────────────────┘
```

| Elemento | Qué hace |
|---|---|
| **Zona de dados** | Ocupa casi toda la pantalla. Los dados caen con su animación y sonido cuando alguien desliza en su móvil; terminan en el valor que decidió el host (FS-001 §3). En un combate caen los dos dados, el del atacante y el del defensor, rotulados |
| **Turno y fase** | Quién juega y qué toca |
| **Lanzar por un jugador** | Aparece cuando un jugador al que le toca lanzar lleva **15 s** sin hacerlo. Queda en el registro público como «lanzado desde la consola» (D-22) |
| **Pausar / reanudar** | Pausa la partida para todos |
| **Minimapa y último suceso** | La misma información pública que el tablero, en pequeño |
| **Avisos de mesa** | Cambio de dispositivo pendiente de confirmar; jugador desconectado |

## 3. Confirmar un cambio de dispositivo

Cuando alguien reclama su asiento desde otro móvil con su PIN (FS-011 §3), la consola muestra «Beto quiere entrar desde otro móvil» con **Aceptar** o **Rechazar**. El dispositivo anterior pierde el acceso al aceptar.

## 4. Fuera de la partida

- **Lobby** (FS-016): emparejar, crear sala, empezar, reanudar.
- **Ajustes del anfitrión** (FS-014 §6): modo de red, redes Wi-Fi, red propia de la Pi, idioma de la sala, volúmenes de audio, copias de seguridad y partidas guardadas. **Solo fuera de una partida en curso** (AC-011.7).

## 5. La app

- La app es solo un envoltorio de `/consola` (S1): recuerda la dirección del host, va a pantalla completa y **mantiene la pantalla encendida**.
- Si pierde la conexión, muestra «Reconectando…» y vuelve sola (FS-012 §3).
- Funciona en horizontal y en vertical; la zona de dados se adapta.

## 6. Criterios de aceptación

- **AC-018.1:** la consola no recibe ni muestra efectivo, tropas exactas ni cartas de nadie (AC-011.2).
- **AC-018.2:** «Lanzar por un jugador» solo aparece tras 15 s sin lanzar, solo para el jugador al que le toca, y queda en el registro público.
- **AC-018.3:** los dados de la consola son los mismos que los del tablero y los que decidió el host.
- **AC-018.4:** la pantalla de la tablet no se apaga mientras la app está abierta (comprobado en S1).
- **AC-018.5:** los ajustes del anfitrión no se pueden abrir durante una partida en curso.

## 7. Preguntas para el creador

1. ~~¿15 s?~~ Sí (D-37).
2. ~~¿Dados en 3D?~~ Sí, validando antes su fluidez en la tablet (D-37).
