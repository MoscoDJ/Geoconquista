# Contexto del sistema y alcance del slice

| Campo | Valor |
|---|---|
| ID | FS-010 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | ADR-001 (aprobado, G2a); plan de arranque §6.3, DEC-05 y E5; D-13, D-28 a D-30, D-32 y D-34 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Qué es el sistema

Un único programa, el **host**, corre en una Raspberry Pi 5 o en una laptop. Hace de árbitro y de servidor: guarda la partida, aplica las reglas y sirve las tres pantallas por la red local. Ninguna función depende de Internet.

```text
                         Red local (modo de red: D-34)
 ┌──────────────────────────────────────────────────────────────────┐
 │ HOST: un ejecutable en Rust                                      │
 │  ├─ servidor HTTP + WebSocket (sirve las pantallas incrustadas)  │
 │  ├─ motor de reglas puro: comando → validación → eventos → estado│
 │  ├─ proyecciones: estado → vista pública / consola / jugador(i)  │
 │  ├─ contenido: mapa, parámetros, cartas y textos (es/en)         │
 │  ├─ persistencia: SQLite (eventos + instantáneas + idempotencia) │
 │  └─ red: modos de D-34 y ajustes del anfitrión                   │
 │  Chromium en kiosko → http://127.0.0.1:<puerto>/tablero          │
 └────────────┬───────────────────────────┬─────────────────────────┘
       /consola (tablet, app Android)      /jugador (móviles, por QR)
```

## 2. Superficies

| Superficie | Dispositivo | Cómo llega | Qué ve |
|---|---|---|---|
| **Tablero** (`/tablero`) | TV conectada al host, en un navegador en modo kiosko | `127.0.0.1`, en el propio host | Vista pública: mapa, recorrido, dados, eventos y espectáculo; suena el audio |
| **Consola** (`/consola`) | Tablet, dentro de la app Android (Capacitor) | IP del host, HTTP en la red local | Vista pública más los controles de mesa (pausar, lanzar por un jugador) y los ajustes del anfitrión. Sin secretos (DEC-06) |
| **Jugador** (`/jugador`) | Móvil de cada jugador, en el navegador | QR del tablero, HTTP en la red local | Vista pública más sus datos privados: efectivo, tropas, cartas y ofertas |

## 3. Componentes

Estructura del repositorio de ADR-001, que se crea tras G3:

| Componente | Lenguaje | Responsabilidad | No hace |
|---|---|---|---|
| `packages/engine` | Rust | Reglas FS-001 a FS-009: decide eventos, los aplica y calcula las proyecciones. Determinista con semilla | Ninguna E/S: ni red, ni disco, ni reloj, ni aleatoriedad sin semilla |
| `packages/protocol` | Rust | Mensajes entre host y pantallas (FS-012). Genera los tipos de TypeScript | Lógica |
| `packages/content` | Rust | Carga y valida mapa, parámetros, cartas y textos | Reglas |
| `apps/server` | Rust | HTTP y WebSocket, sesiones, cola de comandos por partida, persistencia (FS-013), red (FS-014) | Decidir reglas: las delega en el motor |
| `apps/client` | TypeScript con Svelte 5 (D-35) | Las tres pantallas: dibuja vistas y envía comandos. Textos por idioma (FS-009) | Decidir reglas, resultados o dados |
| `apps/console-android` | Capacitor | Empaqueta `/consola`: pide la dirección del host y mantiene la pantalla encendida | Ser un segundo cliente: muestra la misma web de `/consola` |
| `tools/simulator` | Rust | Partidas con bots usando el motor (E4) | — |
| `tools/viewer` | TypeScript | Visor de desarrollo: una persona juega todos los asientos | Ser una superficie del producto |

## 4. Flujo de un comando

1. Una pantalla envía un comando con su ID, la versión del estado que vio y los parámetros (FS-012).
2. El servidor obtiene **quién** lo envía a partir de la sesión, nunca del contenido del mensaje (FS-011).
3. La **cola de la partida** procesa los comandos de uno en uno.
4. El motor valida fase, turno, recursos y objetivo, y decide los eventos. Si el comando no es válido, se rechaza sin cambiar nada.
5. Eventos, nueva versión y resultado del comando se guardan en **una sola transacción** (FS-013).
6. El estado en memoria se actualiza y cada pantalla recibe **su** vista filtrada y los eventos que puede ver.
7. Quien envió el comando recibe el resultado.

## 5. Alcance del vertical slice (E5) — aprobado (D-36)

**Dentro:**

- Las reglas v0 aprobadas: turno, recorrido (variante elegida por el simulador en E4), compra, arancel, hipoteca, venta de emergencia, quiebra, comercio, bloques, reclutamiento, movimiento, combate, espionaje, cartas en la mano, asilo político, victoria por dominio y por límite de rondas.
- Una sola carta: «Filtración», en el mazo de Correo. Las demás casillas especiales no tienen efecto (FS-002 §3).
- Contenido de `familiar_u18`, con todos los textos en español e inglés (FS-009).
- Las tres pantallas con su UX de E3 y el arte del kit A1.
- Guardar, reanudar y recuperarse de cortes de luz y de conexión.
- Modos de red 1 (red de casa) y 3 (sin conexión), y los ajustes del anfitrión para elegirlos (FS-014).
- Host en laptop Linux y en Raspberry Pi 5 (G2b obligatoria para cerrar E5).

**Fuera** (E6 o posterior):

- Tratados, vasallaje y victoria por sumisión (`diplomacy.md`).
- Los mazos de Hacienda, Migración, Mensajería y Verdad o Reto, y los cuatro modos +18.
- Modo de red 2 (hotspot con Internet compartido).
- El catálogo completo de voces del narrador.

## 6. Decisiones abiertas de esta tanda

1. ~~Framework de interfaz~~ **Decidido: Svelte 5** con TypeScript y Vite (D-35).
2. **Formato del contenido** (cartas y textos): se decide en `content/card-catalog-and-governance.md` (tanda 3).

## 7. Criterios de aceptación

- **AC-010.1:** `packages/engine` no depende de ninguna biblioteca de red, disco, hilos ni reloj; una prueba de compilación lo comprueba.
- **AC-010.2:** con la misma semilla, el mismo contenido y la misma secuencia de comandos, el motor produce exactamente los mismos eventos y el mismo estado, en el servidor y en el simulador.
- **AC-010.3:** el ejecutable del host arranca y sirve las tres pantallas sin acceder a Internet (ver FS-014).
