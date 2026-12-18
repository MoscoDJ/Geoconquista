# Estrategia de pruebas

| Campo | Valor |
|---|---|
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | Plan de arranque §8 y CE-09; ADR-001; resultados de S1 y S4; FS-001 a FS-020 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Principio

**Cada regla implementada tiene su spec, su criterio de aceptación y al menos una prueba que pasa** (CE-09). La [matriz de aceptación](acceptance-matrix.md) dice qué prueba cubre cada criterio. Un ejemplo calculado en un documento es una expectativa, no una prueba hasta que se ejecuta.

## 2. Niveles

| Nivel | Qué prueba | Herramienta | Cuándo |
|---|---|---|---|
| **Motor: unidades y escenarios** | Cada regla con sus ejemplos de los documentos (FS-001 a FS-008), escritos como casos con estado inicial, comandos, dados y resultado esperado | `cargo test` | E4 |
| **Motor: propiedades** | Invariantes en miles de partidas aleatorias: efectivo nunca negativo, cada país con un solo dueño, tropas conservadas en combate, determinismo con semilla | `proptest` | E4 |
| **Privacidad** | Las vistas nunca contienen datos ajenos (AC-011.1 a 011.3) y dos historias con los mismos datos autorizados dan las mismas vistas (AC-011.4) | `proptest` sobre las proyecciones | E4 |
| **Contenido** | El validador de FS-020 sobre todos los datos | `cargo test` y al arrancar | E4 |
| **Protocolo y servidor** | Comandos, idempotencia, versiones, reconexión, conexión vigente, límites | Pruebas de integración en Rust con clientes WebSocket simulados (como en S1) | E5 |
| **Persistencia** | Muertes del proceso en momentos aleatorios y recuperación | El arnés de tortura de S4, convertido en prueba | E5 |
| **Pantallas** | Componentes y su comportamiento con vistas de ejemplo | Vitest con Svelte Testing Library | E5 |
| **De extremo a extremo** | Una partida corta con varias pantallas a la vez en navegadores reales | Playwright, sin Internet | E5 |
| **Simulador** | Ritmo y balance: ronda del primer bloque, duración, ventaja de asiento, variante A frente a B | `tools/simulator` | E4 |
| **Dispositivos reales** | Lo que S1 probó a mano: QR, reconexión, modo avión, pantalla encendida, sin Internet | Lista de comprobación, como la de S1 | E5 y G2b |
| **Sesiones con personas** | Diversión, duración, agencia, uso del móvil | [Plan de sesiones](playtest-plan.md) | E5 y E6 |

## 3. Integración continua

En GitHub Actions, en cada *pull request*:

1. `cargo fmt --check`, `cargo clippy` sin avisos y `cargo test`.
2. Comprobación de que los tipos de TypeScript generados desde el protocolo están al día (AC-012.8).
3. Validación del contenido (AC-020.1).
4. Comprobación de tipos y pruebas de las pantallas (`svelte-check`, Vitest).
5. Pruebas de extremo a extremo con Playwright, con la red bloqueada salvo el host (AC-014.1).
6. Que cada criterio de aceptación de una spec `APROBADO` tenga su fila en la matriz.

## 4. Lo que no se puede automatizar

- **Corte de corriente** en la Pi (AC-013.1): prueba manual en G2b, desenchufando con el arnés corriendo desde otra máquina.
- **Legibilidad a 2 m** (AC-017.1): con personas, frente a la TV real.
- **Comportamiento de cada móvil** sin Internet (AC-014.2): con dispositivos reales.

## 5. Datos de prueba

- Escenarios con **semilla fija**: el mismo escenario da siempre los mismos dados y el mismo resultado.
- Partidas de ejemplo guardadas, para probar la recuperación y la compatibilidad de versiones.
- Ningún dato personal real en las pruebas.
