# Despliegue

| Campo | Valor |
|---|---|
| ID | FS-015 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | ADR-001 (aprobado); D-32 (Pi 5 con SSD); D-34; plan de arranque DEC-05 y E7 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Qué se distribuye

| Pieza | Formato | Plataformas |
|---|---|---|
| **Host** | Un solo ejecutable, con las pantallas, el contenido y SQLite dentro | Linux x86_64 y Linux ARM de 64 bits (Raspberry Pi OS de 64 bits). Windows y macOS no se prometen hasta validarlos |
| **App de la consola** | APK de Android | Android 8 o superior; Android es la plataforma principal (D-03). iPad, más adelante |
| **Imagen para la Pi** (propuesta, E7) | Raspberry Pi OS con el host, el kiosko y la red ya configurados | Pi 5 (referencia, D-32) |

## 2. El host

- **Servicio:** el host corre como servicio de `systemd`: arranca con el equipo y se reinicia solo si falla.
- **Carpeta de datos:** la base de datos y los ajustes viven en una carpeta propia del usuario del servicio (por ejemplo, `/var/lib/geoconquista`). Se conserva al actualizar.
- **Puerto:** 8642 por defecto, configurable.
- **Cortafuegos:** la instalación abre el puerto solo a la red local (FS-014 §5).
- **Tablero:** en la Pi, el sistema arranca Chromium en modo kiosko apuntando a `http://127.0.0.1:8642/tablero`, sin salvapantallas ni reposo. Los detalles (Wayland o `labwc`, *wake lock*, rendimiento) se fijan en ADR-002 con S2.

## 3. Versiones

- **Versión del producto:** versionado semántico (`MAYOR.MENOR.PARCHE`).
- **Versión del protocolo:** independiente. La app de la tablet comprueba que coincide con la del host (FS-012 §2).
- **Versiones de reglas y de contenido:** se guardan con cada partida (FS-013).
- **Actualizar el host:** se sustituye el ejecutable y se reinicia el servicio; la carpeta de datos no se toca. Una partida guardada con reglas anteriores se rechaza o se migra (FS-013 §3).

## 4. La app de la consola

- **Desarrollo:** APK de depuración, instalado por USB (S1).
- **Publicación** (E7): APK firmado en las *releases* de GitHub, y más adelante Google Play.
- **Firma:** la versión que se entregue va firmada con una clave de publicación propia del proyecto, guardada fuera del repositorio. Dónde se guarda y quién la custodia se decide antes de E7.

## 5. Guía de instalación (E7)

Criterio de salida de E7: una instalación limpia en la Pi siguiendo **solo** la guía. Debe cubrir el ejecutable, el servicio, el kiosko, el cortafuegos, los modos de red y la app de la tablet.

## 6. Criterios de aceptación

- **AC-015.1:** el host arranca como servicio tras encender la Pi y el tablero aparece a pantalla completa sin intervención.
- **AC-015.2:** tras un fallo del proceso, el servicio lo reinicia y las pantallas se reconectan solas.
- **AC-015.3:** actualizar el ejecutable conserva las partidas guardadas.
- **AC-015.4:** el ejecutable para ARM de 64 bits funciona en la Pi 5 con Raspberry Pi OS de 64 bits.
