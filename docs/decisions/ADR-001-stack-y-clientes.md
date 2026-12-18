# ADR-001 — Tecnología y clientes

| Campo | Valor |
|---|---|
| Estado | **`APROBADO`**, con la evidencia de S4, S1 y S3 |
| Fecha | 2026-12-17 |
| Origen | D-02 (QR sin instalar), D-03 (tablet Android), D-31 (Rust en servidor y motor); plan de arranque DEC-03 y DEC-04 |
| Aprobación | Creador, 2026-12-17 (G2a, D-33) |

## Contexto

Lo que la tecnología tiene que cumplir:

- **Móviles sin instalar nada:** los jugadores entran por QR desde el navegador (D-02). Las tres pantallas (tablero, consola y móvil) son, por tanto, páginas web.
- **Tablet como app Android** (D-03) que se conecta al host por la red local y mantiene la pantalla encendida.
- **Sin Internet:** todo se sirve desde el host (`AGENTS.md` §6).
- **El host manda:** el servidor es la única autoridad y filtra lo que ve cada pantalla.
- **Partidas reproducibles:** generador aleatorio con semilla; misma semilla y mismos comandos, mismo resultado (AC-001.1).
- **Partidas que no se pierden:** el estado se guarda de forma duradera tras cada comando.
- **Host modesto:** una Raspberry Pi 5 o una laptop.
- **Prioridades del creador (D-31):** estabilidad y velocidad de ejecución. Además, el creador quiere practicar Rust.

## Decisión candidata

**Rust en el servidor, el motor, el protocolo y el simulador. TypeScript en las tres pantallas, que son web.**

| Pieza | Tecnología candidata | Por qué |
|---|---|---|
| **Motor** (reglas, sin E/S) | Rust. Generador aleatorio ChaCha con semilla. Pruebas por propiedades (`proptest`) | Los tipos del compilador impiden mezclar la vista pública con la privada y obligan a tratar todos los casos de cada fase. Es lo que más protege CE-04 (cero filtraciones) |
| **Protocolo** | Tipos en Rust con `serde`, JSON por WebSocket, con versión. Los tipos de TypeScript se **generan** desde Rust | Una sola definición de cada mensaje. Si cambia en Rust y el cliente no se adapta, el cliente no compila |
| **Contenido** | Archivos de datos (mapa, parámetros, cartas y textos por idioma) validados al cargar | Las cifras y los textos viven en datos (`AGENTS.md` §6, FS-009) |
| **Servidor** | Rust con `tokio` y `axum` (HTTP y WebSocket). Los archivos de las pantallas van **dentro del ejecutable** | Un solo archivo para montar la partida: se descarga y se ejecuta, sin instalar nada más |
| **Persistencia** | SQLite con `rusqlite`, incluida en el ejecutable, en modo WAL con `synchronous=FULL` | Duradera ante caídas; se valida en S4 |
| **Pantallas** (`/tablero`, `/consola`, `/jugador`) | TypeScript con Vite. El framework de interfaz (React o Svelte) se elige en E3 | El ecosistema web es el más maduro para el arte, las animaciones, el mapa vectorial y el audio que pide la dirección de arte A |
| **App de la tablet** | Capacitor, que empaqueta la misma web de `/consola` | No hay un segundo cliente que mantener; se valida en S1 |
| **Simulador** | Programa en Rust que usa el motor directamente | Miles de partidas con bots en segundos (E4) |
| **Visor de desarrollo** | La web de las pantallas contra un servidor local. Opcional: el motor compilado a WebAssembly | Mismo motor en todas partes, sin reescribir reglas |

**Distribución:** un ejecutable por plataforma. Linux de 64 bits y Linux ARM de 64 bits (Raspberry Pi) son las plataformas objetivo; Windows y macOS no se prometen hasta validarlos.

**Estructura del repositorio:** la del plan de arranque §6.3, con un espacio de trabajo de Cargo para las piezas en Rust (`packages/engine`, `packages/protocol`, `packages/content`, `apps/server`, `tools/simulator`) y uno de pnpm para las web (`apps/client`, `apps/console-android`, `tools/viewer`). Se crea solo tras G3.

### Qué acelera Rust y qué no

- **Sí:** el servidor, el motor y el simulador, y el arranque y la memoria en la Pi.
- **No:** la fluidez de las animaciones en los móviles y en la pantalla del tablero. Depende del código web de las pantallas y se mide en S1 (móviles) y S2 (Pi).

## Qué deben demostrar los spikes para aprobar este ADR (G2a)

| Spike | Debe demostrar |
|---|---|
| **S4. Persistencia** | Con `rusqlite` en WAL y `synchronous=FULL`, matar el proceso (`kill -9`) antes, durante y después de guardar un comando no deja la partida corrupta ni el comando duplicado. Se mide el tiempo de guardado por comando; la meta se fija con los datos |
| **S1. Red y dispositivos** | El servidor en Rust sirve las pantallas y el WebSocket a un Android antiguo y a un iPhone que entran por QR. La carga inicial del móvil cabe en la meta de ≤ 5 MB. Los móviles se reconectan tras bloquearse. La app de Capacitor de la tablet conecta por HTTP sin cifrar a la IP del host y mantiene la pantalla encendida |
| **S3. Sin Internet** | Todo lo de S1 funciona con un router sin conexión a Internet |
| **Tipos generados** | Un cambio en un mensaje del protocolo en Rust hace fallar la compilación del cliente en TypeScript hasta que se adapta |

## Evidencia

### S4. Persistencia (2026-12-17, «el cubo»: Linux x86_64, NVMe ext4)

Rama `spike/s4`, carpeta `spikes/s4-persistencia/`; el informe completo está en su `README.md`.

- **Más de 1900 muertes con `kill -9`** en momentos aleatorios, incluidas muertes durante la recuperación al arrancar. Tras cada una: base de datos íntegra, **ningún comando confirmado perdido**, **ninguno aplicado dos veces**, y rehacer la partida desde los eventos da el mismo estado que recuperar desde la última instantánea.
- Los comandos que se guardaron justo antes de morir, sin llegar a responder, se reintentaron con el mismo ID y se reconocieron como duplicados (CE-07, AC-PERS-01).
- Una partida guardada con otra versión de reglas se rechaza con un mensaje claro (AC-PERS-02).
- **Tiempo de guardado por comando con `synchronous=FULL`:** mediana 5,7 ms, p99 de 10–11 ms, máximo 15,6 ms. Con `NORMAL` es unas 100 veces más rápido, pero sin garantía ante cortes de luz.
- **Meta propuesta:** p99 del guardado por comando ≤ 50 ms en el almacenamiento del host. La laptop la cumple con holgura; la Pi se mide en G2b.
- **Limitación:** el modo `OFF`, sin ninguna sincronización con el disco, también supera las muertes con `kill -9`, porque los datos siguen en la caché del sistema operativo. Matar el proceso **no** prueba la durabilidad ante un corte de corriente. Esa prueba, desenchufando la Pi con el arnés corriendo desde otra máquina, se hace en G2b (ADR-002).

**Conclusión:** SQLite con `rusqlite`, WAL y `synchronous=FULL`, un comando por transacción y la respuesta después del commit, cumple lo que S4 debía demostrar en laptop.

### S1 y S3. Red local y dispositivos (2026-12-17, red de casa)

Rama `spike/s1`, carpeta `spikes/s1-red/`; el informe completo está en su `README.md`. Dispositivos: Pixel 11 Pro XL, iPhone 17 Pro Max y Xiaomi Pad 7 (Android 16, HyperOS 3).

- **Servidor en Rust** de 3,1 MB con las tres pantallas dentro; la web pesa 11 KB (5 KB comprimida), muy por debajo de la meta de 5 MB.
- **Móviles por QR:** el Pixel y el iPhone abren la página del jugador, lanzan los dados deslizando el dedo y estos caen en la tablet y en el tablero. Carga de 16–61 ms y latencia de 4–20 ms.
- **Reconexión:** tras bloquear el móvil, tras el modo avión y tras reiniciar el servidor, los tres dispositivos vuelven solos. Una tirada hecha sin conexión se envía al reconectar y se aplica **una sola vez**.
- **Tablet:** la app de Capacitor conecta por HTTP sin cifrar a la IP del host y **mantiene la pantalla encendida** (comprobado con el apagado del sistema en 15 s y con contraprueba).
- **Tipos generados:** un cambio en un mensaje en Rust hizo fallar la compilación del cliente hasta adaptarlo.
- **Sin Internet (S3):** la web no contiene ninguna URL externa y carga con la red bloqueada salvo el host. El iPhone y la tablet funcionaron con el cable de Internet del router desconectado. **El Pixel no:** Android pasa a datos móviles cuando el Wi-Fi no tiene Internet y deja de llegar al host.

**Conclusión:** la tecnología cumple S1. S3 se cumple en lo que depende del juego (nada sale a Internet), pero el modo sin Internet necesita resolver el comportamiento de Android. Se resuelve con los tres modos de red de D-34: en el modo «sin conexión», la Pi crea su red y responde a las comprobaciones de conectividad de Android e iOS (se prueba en G2b, ADR-002). Con Internet en el Wi-Fi, el caso normal en casa, no hay problema.

**Hallazgos para E3:** el estado de cada dispositivo debe depender de su conexión vigente (una conexión vieja que caduca no lo desconecta); el cortafuegos del host debe cubrirse en la instalación; los IDs de comando no pueden usar `crypto.randomUUID` por HTTP.

## Alternativas consideradas

- **TypeScript en todo** (recomendación DEC-04 del plan): un solo lenguaje, iteración más rápida y más colaboradores posibles. Es viable; se descarta por la prioridad del creador en estabilidad y velocidad (D-31).
- **Rust en todo, con la interfaz en WebAssembly** (Leptos, Dioxus o Yew): un solo lenguaje, pero el ecosistema de animación y arte es mucho menos maduro y frenaría la calidad visual.
- **Tauri 2 en lugar de Capacitor para la tablet:** se reconsidera si Capacitor no pasa S1.
- **Flutter o Dart** (opciones A y B del plan): descartadas en el plan por sus descargas desde CDN y por el peso en el navegador del móvil.

## Consecuencias

- **Positivas:** un solo ejecutable para el anfitrión; muchos errores se detectan al compilar; simulador rápido; menos memoria en la Pi; práctica de Rust para el creador.
- **Negativas:**
  - Dos lenguajes y un paso de generación de tipos entre ellos.
  - Iteración más lenta mientras las reglas v0 cambian (RK-14); se mitiga con las cifras en datos.
  - Compilación más lenta que en TypeScript.
  - Menos colaboradores conocen Rust.

## Pendiente

- S4 en la Pi, con prueba de corte de corriente, y la Pi como punto de acceso para el modo sin Internet: G2b (ADR-002).
- ~~Framework de interfaz~~: Svelte 5 (D-35). Formato de los datos de contenido: en E3.
- Pantalla pública en la Pi: ADR-002, con S2.
