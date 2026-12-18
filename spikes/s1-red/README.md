# Spike S1 — Red local, móviles y app de la tablet

**Código desechable** (rama `spike/s1`, nunca se fusiona). Sus conclusiones pasan a `docs/decisions/ADR-001-stack-y-clientes.md`.

## Qué prueba

Lo que ADR-001 pide a S1 y S3:

- Un servidor en **Rust** (`axum`) que sirve las tres pantallas **desde dentro del ejecutable**, sin CDN ni Internet.
- Los móviles entran **por QR**, por HTTP en la red local, y lanzan los dados **deslizando el dedo** (D-13). El host decide el resultado.
- WebSocket con **reconexión** automática, latido para medir la latencia, estado completo al reconectar e **idempotencia** de los comandos.
- Una **app Android** (Capacitor) para la tablet que carga `/consola` desde el host por HTTP sin cifrar y **mantiene la pantalla encendida**.
- Los mensajes se definen en Rust y sus **tipos de TypeScript se generan** (`ts-rs`).

## Piezas

| Carpeta | Qué es |
|---|---|
| `src/protocol.rs` | Los mensajes, definidos en Rust. `cargo test` genera `web/src/generated/*.ts` |
| `src/main.rs` | Servidor: páginas incrustadas, QR, WebSocket, dados con semilla, métricas de los dispositivos |
| `web/` | Cliente en TypeScript con Vite, sin framework: `/tablero`, `/consola` y `/jugador` |
| `consola-android/` | App de Capacitor para la tablet: pide la dirección del host y carga `/consola` |

## Cómo se construye y se ejecuta

```bash
cargo test                        # genera los tipos de TypeScript
(cd web && pnpm install && pnpm build)
cargo build --release             # incrusta web/dist en el ejecutable
./target/release/s1-red           # puerto 8642; o: s1-red <puerto> <ip>
```

App de la tablet (necesita JDK 21; el de `~/.gradle/gradle.properties` se sustituye solo para esta compilación):

```bash
cd consola-android && pnpm install && npx cap sync android
cd android && ./gradlew -Dorg.gradle.java.home=$HOME/.local/share/jdk/jdk-21.0.13.1+2 assembleDebug
# APK: consola-android/android/app/build/outputs/apk/debug/app-debug.apk
```

**Cortafuegos:** si el host tiene `ufw` con la entrada bloqueada por defecto, hay que abrir el puerto a la red local:
`sudo ufw allow from 192.168.50.0/24 to any port 8642 proto tcp comment 'Geoconquista S1'`

## Resultados automáticos (2026-12-17, «el cubo», Rust 1.100, Vite 8, TypeScript 7)

**Tamaños**

| Pieza | Tamaño |
|---|---|
| Web completa (HTML + CSS + JS) | 11,3 KB; unos 5 KB comprimida con gzip |
| Ejecutable del servidor, con la web dentro | 3,1 MB |
| APK de la tablet (depuración) | 4,7 MB; Android 8 o superior |

La web del spike es mínima; la del juego real pesará mucho más por el arte. Lo que se valida aquí es el camino: servir desde el ejecutable, por HTTP y sin CDN.

**Protocolo** (13 comprobaciones con tres clientes simulados en Node): todas OK.

- La tirada de un jugador llega a la consola y al tablero, con dados entre 1 y 6.
- Un reintento con el mismo ID devuelve la misma tirada, marcada como duplicada, solo a quien reintenta.
- La consola no puede lanzar dados.
- Al desconectar, el tablero lo ve; al reconectar con el mismo ID, el host lo reconoce y le envía el estado completo.
- Un mensaje no válido devuelve un error sin cerrar la conexión.
- 100 tiradas seguidas llegan todas y en orden.

**Tipos generados:** se renombró en Rust un campo tal como viaja (`d1` → `dado1`, con `serde(rename)`). El servidor siguió compilando; el cliente en TypeScript dejó de compilar en las cuatro líneas que usaban el campo. Al restaurarlo, todo compiló de nuevo.

## Pruebas con dispositivos reales (2026-12-17)

Dispositivos: **Pixel 11 Pro XL** (Android, Chrome), **iPhone 17 Pro Max** (iOS 27.2.1, Safari) y **Xiaomi Pad 7** (Android 16, HyperOS 3, con la app). Red de casa 192.168.50.x; host «el cubo» (`ufw` con el puerto 8642 abierto a la red local).

| # | Prueba | Resultado |
|---|---|---|
| 1 | Los móviles abren `/jugador` escaneando el QR | ✅ Pixel e iPhone |
| 2 | Deslizar lanza los dados; caen en la consola y en el tablero | ✅ |
| 3 | Carga y bytes | ✅ iPhone 50 ms; Pixel 49 ms al recargar (12 KB la primera vez, 0,8 KB después gracias a la caché). Una primera carga del Pixel tardó 5,6 s y no se repitió. Tablet (app) 111 ms |
| 4 | Latencia del latido | ✅ 4–20 ms en los móviles, 23–37 ms en la tablet |
| 5 | Bloquear y desbloquear: se reconecta solo | ✅ Pixel, iPhone y tablet. También tras reiniciar el servidor: los tres volvieron solos |
| 6 | Modo avión con una tirada hecha sin conexión | ✅ Pixel e iPhone: al reconectar, la tirada pendiente llegó en el mismo segundo y se aplicó **una sola vez** |
| 7 | App de la tablet por HTTP sin cifrar a la IP del host | ✅ (la instalación por USB en HyperOS exige activar «Instalar vía USB» y aceptar un aviso en la tablet) |
| 8 | La tablet no apaga la pantalla | ✅ Con el apagado del sistema en 15 s, la pantalla siguió encendida 45 s con la consola abierta. Contraprueba: en la pantalla de inicio se apagó a los 15 s |
| 9 | **S3**, sin Internet (cable del router desconectado, datos móviles activos) | ⚠️ **iPhone** ✅ cargó de cero y jugó. **Tablet** ✅ mantuvo la conexión todo el corte. **Pixel** ❌ Android pasó a datos móviles al ver el Wi-Fi sin Internet y no llegó al host hasta reconectar el cable |

Además, comprobado en el host: la web y la app no contienen ninguna URL externa, y `/jugador` carga y queda «sincronizada» en Chrome con toda la red bloqueada salvo el host.

## Hallazgos

1. **Android abandona un Wi-Fi sin Internet** cuando tiene datos móviles. Con Internet en el Wi-Fi no pasa (el caso normal en casa). Se resuelve con los tres modos de red de D-34: en el modo «sin conexión», la Pi crea su red y responde a las comprobaciones de conectividad de Android e iOS, para que los móviles consideren válido el Wi-Fi (se prueba en G2b).
2. **Conexión vigente:** al volver de modo avión el móvil abre una conexión nueva mientras la vieja aún no ha caducado en el servidor. Al caducar, marcaba al dispositivo como desconectado aunque siguiera conectado. Corregido: el estado depende solo de la conexión vigente de cada dispositivo. El protocolo definitivo (E3) debe incluirlo.
3. **Cortafuegos del host:** con `ufw` bloqueando la entrada, los móviles no llegan. La guía de instalación (E7) debe cubrirlo, o el ejecutable debe detectarlo y avisar.
4. **`crypto.randomUUID` no existe por HTTP** (solo en contextos seguros): los IDs de comando se generan con `crypto.getRandomValues`.
5. **JDK 21:** Capacitor 9 lo exige.
