# Spike S4 — Persistencia duradera en SQLite

**Código desechable** (rama `spike/s4`, nunca se fusiona). Sus conclusiones están en `docs/decisions/ADR-001-stack-y-clientes.md`.

## Qué prueba

El modelo de DEC-07 del plan de arranque, en Rust con `rusqlite`:

- registro de eventos de solo inserción, instantáneas cada 50 eventos y tabla de idempotencia por ID de comando;
- cada comando se guarda en **una sola transacción** y solo después se responde `ACK`;
- SQLite en modo WAL, con `synchronous` en `FULL`, `NORMAL` u `OFF`.

El motor es de juguete (transferencias y dados con semilla ChaCha8). Basta para probar la persistencia.

## Cómo se ejecuta

```bash
cargo build --release
B=./target/release/s4-persistencia
$B torture /ruta/tortura.db full 300 40   # 300 muertes con kill -9, cada una hasta 40 ms después de arrancar
$B torture /ruta/rapida.db full 1000 3    # 1000 muertes muy tempranas, incluidas durante la recuperación
$B bench /ruta/bench.db full 3000         # tiempo de guardado por comando
$B version-check /ruta/version.db         # AC-PERS-02
$B verify /ruta/tortura.db                # revisar una base de datos
```

Las bases de datos de prueba no deben estar en una carpeta sincronizada (Syncthing) ni en `tmpfs` si se mide el tiempo: en memoria sincronizar con el disco no cuesta nada.

## Qué comprueba la tortura

Después de **cada** muerte:

1. `PRAGMA integrity_check` devuelve `ok`.
2. Todo comando que recibió `ACK` está guardado (AC-PERS-01).
3. Ningún comando tiene más de un evento: nada se aplicó dos veces.
4. Rehacer la partida desde cero da el mismo estado que recuperar desde la última instantánea, y cada instantánea coincide con el estado rehecho hasta su versión.
5. El comando que estaba en vuelo al morir se reintenta con el mismo ID: si había llegado a guardarse, se reconoce como duplicado y no se vuelve a aplicar (CE-07).

Al final, además: el número de comandos guardados es igual al de comandos confirmados, el número de eventos es igual al de comandos aplicados, y el dinero total se conserva.

## Resultados (2026-12-17, «el cubo»: Linux x86_64, NVMe con ext4, Rust 1.100, SQLite incluido en `rusqlite` 0.44)

| Prueba | Resultado |
|---|---|
| `full`, 300 muertes, en tmpfs | OK · 60 578 comandos confirmados · 13 guardados sin ACK al morir, reintentados sin duplicar |
| `normal`, 300 muertes, en tmpfs | OK |
| `off`, 300 muertes, en tmpfs | OK (ver la limitación de abajo) |
| `full`, 1000 muertes tempranas, en tmpfs | OK · 56 guardados sin ACK, reintentos detectados como duplicados |
| `full`, 300 muertes, en NVMe | OK |
| Versión de reglas distinta | Rechazada con mensaje claro (AC-PERS-02) |

**Tiempo de guardado por comando, NVMe ext4, 3000 comandos:**

| Modo | Mediana | p95 | p99 | Máximo |
|---|---|---|---|---|
| `full` | 5,7 ms | 6,4 ms | 10,2–10,8 ms | 15,6 ms |
| `normal` | 0,06 ms | 0,10 ms | 0,14 ms | 14,8 ms |
| `off` | 0,04 ms | 0,09 ms | 0,14 ms | 0,3 ms |

## Conclusiones

1. **El modelo funciona:** con un comando por transacción y el ACK después del commit, ninguna muerte del proceso pierde un comando confirmado, corrompe la base de datos ni aplica nada dos veces.
2. **`full` es asumible:** unos 6 ms por comando en NVMe. En un juego de mesa hay un comando cada pocos segundos, así que no se nota.
3. **Matar el proceso no prueba la durabilidad ante un corte de luz.** El modo `off`, sin ninguna sincronización con el disco, también pasa la tortura: tras un `kill -9` los datos siguen en la caché del sistema operativo. La diferencia entre `full`, `normal` y `off` solo aparece si se corta la corriente. Eso queda para **G2b**, en la Raspberry Pi y con su almacenamiento real.

## Pendiente para G2b (Pi)

- Medir el tiempo de guardado en la microSD y en un SSD.
- **Prueba de corte de corriente:** el arnés de tortura corre en otra máquina y envía los comandos por red; se desenchufa la Pi a mitad de la prueba; al reiniciar se comprueba que todo comando con ACK sigue ahí. Se repite varias veces con `full` y, como control, con `normal`.
