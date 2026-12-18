# Red local y modo sin Internet

| Campo | Valor |
|---|---|
| ID | FS-014 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | D-34 (modos de red); plan de arranque DEC-08 y AC-NET-01; resultados de S1 y S3 (ADR-001) |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Principio

**El juego nunca necesita Internet.** Lo único que importa es que el tablero, la consola y los móviles lleguen al host por la red local. Los modos de red resuelven cómo se consigue eso en cada lugar.

## 2. Modos de red (D-34)

| Modo | Red de juego | Internet para los jugadores | Qué hace el host | Slice |
|---|---|---|---|---|
| **1. Red de casa** | El Wi-Fi del lugar | El del lugar | Se conecta a esa red por Wi-Fi o cable | ✅ E5 |
| **2. Hotspot de la Pi** | La red Wi-Fi de la Pi | El que le llega a la Pi por **Ethernet** | Crea su red y comparte el Internet del cable | E6 |
| **3. Sin conexión** | La red Wi-Fi de la Pi | Ninguno | Crea su red y responde a las comprobaciones de conectividad (§4) | ✅ E5 |

Los modos 2 y 3 solo se ofrecen en un host que pueda crear una red Wi-Fi (la Pi). En una laptop se usa el modo 1.

## 3. Cómo entran los dispositivos

- **QR principal:** `http://<IP del host>:<puerto>/jugador?sala=<código>`. Usa la IP numérica, sin depender de DNS ni de mDNS.
- **Respaldo:** escribir la dirección que muestra el tablero.
- **En los modos 2 y 3**, el tablero muestra además un **QR de la red Wi-Fi** (formato `WIFI:T:WPA;S:<nombre>;P:<contraseña>;;`), que Android e iOS entienden sin escribir la contraseña. Primero se escanea ese, luego el de la partida.
- **Puerto por defecto:** 8642, configurable.

## 4. El problema de Android sin Internet

S3 demostró que **Android abandona un Wi-Fi sin Internet** si tiene datos móviles, y entonces no llega al host. iOS y la tablet sin datos sí se quedaron.

**Solución en el modo 3:** el host es el servidor DHCP y DNS de su propia red, y **responde él mismo** a las comprobaciones de conectividad de los sistemas, para que consideren válido el Wi-Fi:

| Sistema | Comprobación | Respuesta del host |
|---|---|---|
| Android | `connectivitycheck.gstatic.com/generate_204`, `www.google.com/gen_204`, `clients3.google.com/generate_204` | `204 No Content` |
| iOS y macOS | `captive.apple.com/hotspot-detect.html` | La página de «Success» que espera Apple |
| Windows | `www.msftconnecttest.com/connecttest.txt` | `Microsoft Connect Test` |

Cualquier otro nombre se resuelve a la IP del host y no lleva a ningún sitio. **Consecuencia que hay que explicar a los jugadores en el lobby:** mientras estén en la red del juego en modo 3, sus otras apps (mensajes, notificaciones) no tendrán Internet.

**Respaldo**, si un móvil aun así se pasa a datos: el lobby muestra cómo mantener el Wi-Fi en Android (aceptar «Mantener conexión» o desactivar los datos durante la partida).

## 5. Cortafuegos del host

S1 mostró que un cortafuegos con la entrada bloqueada (por ejemplo `ufw`) impide llegar al host. La instalación (FS-015) abre el puerto solo a la red local, y el host comprueba al arrancar si el puerto es accesible y lo indica en el tablero si no lo es.

## 6. Ajustes del anfitrión (propuesta de D-34)

- Se abren desde la **consola emparejada** y solo fuera de una partida (FS-011, AC-011.7).
- Permiten: elegir el modo; buscar redes Wi-Fi y conectarse (modo 1); poner nombre y contraseña a la red propia (modos 2 y 3).
- El host aplica la configuración a través de **NetworkManager**, el gestor de red de Raspberry Pi OS.
- **Primer arranque:** si la Pi no conoce ninguna red ni tiene cable con Internet, arranca en **modo 3** con un nombre y una contraseña de fábrica que muestra la TV. La tablet se une a esa red y, desde la consola, se configura el resto. Si detecta un cable con Internet, ofrece el modo 2.
- Si al cambiar de modo la tablet pierde la conexión (por ejemplo, al pasar de la red de la Pi a la de casa), la TV muestra el QR y la dirección nuevos.

## 7. Lo que se valida en G2b (ADR-002)

- Modo 3 en la Pi 5: el Pixel, que falló en S3, se queda en el Wi-Fi y llega al host.
- Modo 2: Internet compartido desde el cable a los jugadores.
- Ajustes del anfitrión desde la tablet, incluido el primer arranque.
- 8 dispositivos a la vez (6 móviles, la tablet y margen) estables durante 2 horas.

## 8. Criterios de aceptación

- **AC-014.1** (antes AC-NET-01): con la conexión a Internet y el DNS externo bloqueados, se crea, juega, guarda y reanuda una partida sin ninguna petición a dominios externos, comprobado con la captura de red del navegador.
- **AC-014.2:** en el modo 3, un Android con datos móviles activos se queda en el Wi-Fi de la Pi y mantiene la partida.
- **AC-014.3:** en los modos 2 y 3, el QR de la red Wi-Fi conecta un Android y un iPhone sin escribir la contraseña.
- **AC-014.4:** si el puerto del host no es accesible desde la red local, el tablero lo indica.
- **AC-014.5:** en el primer arranque sin redes conocidas, la Pi ofrece el modo 3 y la tablet puede configurarla desde la consola.
