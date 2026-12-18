# Persistencia

| Campo | Valor |
|---|---|
| ID | FS-013 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | Plan de arranque DEC-07, CE-07 y §8.2; ADR-001 (aprobado) y resultados de S4 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Modelo

El modelo que validó S4:

- **Registro de eventos** de solo inserción: todo lo que pasó, en orden.
- **Instantáneas** del estado cada `instantanea_cada` = 50 eventos, para recuperar rápido.
- **Tabla de idempotencia**: el resultado de cada comando, por su ID (FS-012 §4).
- **Partidas:** cada partida guarda su semilla, la versión de las reglas y la del contenido, el modo de juego, los asientos y su estado (`en_curso`, `en_pausa`, `terminada`).

## 2. Base de datos

- **SQLite** incluida en el ejecutable (`rusqlite`), en modo **WAL** con **`synchronous=FULL`**.
- Un solo archivo para todas las partidas del host, en la carpeta de datos (FS-015).
- Cada comando aceptado guarda sus eventos, su resultado y la nueva versión en **una sola transacción**. Solo después se responde y se actualizan las pantallas.
- Un comando rechazado también guarda su resultado, para que un reintento reciba la misma respuesta.

## 3. Recuperación

- **Al arrancar:** `PRAGMA integrity_check`. Si falla, la base se abre solo para lectura y el tablero avisa; nunca se sobrescribe una base dañada.
- **Al reanudar una partida:** se carga la última instantánea y se aplican los eventos posteriores. Se comprueba que no haya huecos en las versiones.
- **Versiones** (antes AC-PERS-02): una partida guardada con otras reglas u otro contenido se rechaza con un mensaje claro, salvo que exista una migración documentada y aprobada.

## 4. Privacidad

La semilla, el orden de los mazos y el registro completo son de nivel `sistema` (FS-011 §5): no se envían a ninguna pantalla. Lo que se exporte para el público al terminar (historia de la partida, estadísticas) se calcula solo con eventos públicos.

## 5. Copias y limpieza

- Con WAL, copiar el archivo mientras el host escribe puede dar una copia inconsistente. Las copias se hacen con la API de copia en caliente de SQLite, desde los ajustes del anfitrión.
- Las partidas terminadas se conservan hasta que el anfitrión las borre.

## 6. Lo que falta validar

- **Corte de corriente real** en la Pi 5 con SSD: desenchufar con el arnés de S4 corriendo desde otra máquina (G2b).
- **Tiempo de guardado en la Pi:** la meta propuesta en ADR-001 es un p99 ≤ 50 ms por comando.

## 7. Criterios de aceptación

- **AC-013.1** (antes AC-PERS-01): tras un corte de corriente se conserva todo comando confirmado, incluido el último. Un comando en vuelo puede estar guardado o no; al reintentarlo con su ID se aplica como máximo una vez. Se prueba con fallos antes del commit, entre el commit y la respuesta, y después de responder.
- **AC-013.2** (antes AC-PERS-02): una partida guardada con otras versiones de reglas o contenido se rechaza con un mensaje claro.
- **AC-013.3:** reconstruir una partida desde cero con todos sus eventos da el mismo estado que recuperarla desde la última instantánea.
- **AC-013.4:** una base de datos que no pasa `integrity_check` se abre solo para lectura y el tablero lo indica.
- **AC-013.5:** en la Pi 5 con SSD, el p99 del guardado por comando es ≤ 50 ms.
