# Protocolo

| Campo | Valor |
|---|---|
| ID | FS-012 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | ADR-001 (aprobado) y hallazgos de S1; plan de arranque §6.3 (autoridad, reconexión, estados de UX) y §8.2; FS-011 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Transporte

- **HTTP** sirve las pantallas (archivos incrustados en el ejecutable) y el QR.
- **WebSocket** en `/ws`: una conexión por pantalla, con mensajes de texto en **JSON**.
- **Definición única:** los mensajes se definen en Rust (`packages/protocol`) y sus tipos de TypeScript se generan automáticamente. La integración continua comprueba que los tipos generados están al día (ADR-001).
- **Nombres en el JSON:** en español y `snake_case` (`lanzar_dados`, `version_esperada`), igual que los identificadores de datos de `parameters.md`. El campo `tipo` distingue cada mensaje.

## 2. Versión del protocolo

- Cada pantalla envía su `version_protocolo` al conectar.
- Si no coincide con la del host, el host responde `version_incompatible` y la pantalla pide actualizarse. Le pasa sobre todo a la app de la tablet, que se instala aparte.

## 3. Ciclo de una conexión

1. La pantalla abre el WebSocket y envía `hola` con su versión de protocolo, su token de sesión (si tiene), su idioma y su ID de dispositivo.
2. El host responde `bienvenida` con la **vista completa** para su rol (FS-011 §6) y la versión del estado. Al reconectar se envía siempre la vista completa, nunca un diff.
3. **Conexión vigente:** si el mismo dispositivo abre una conexión nueva, la anterior deja de contar. Cuando esa conexión vieja caduque, no cambia el estado del dispositivo (hallazgo de S1).
4. **Latido:** la pantalla envía `ping` cada 3 s. Sin `pong` en 10 s, da la conexión por muerta y reconecta.
5. **Reconexión:** espera 0,3 s y la duplica en cada intento, hasta un máximo de 5 s. Reconecta en el acto al volver a primer plano o al recuperar la red.

## 4. Comandos

Todo lo que una pantalla pide es un comando:

```json
{ "tipo": "comando", "id_comando": "…", "version_esperada": 42, "accion": { "tipo": "comprar", "pais": "BRA" } }
```

- **`id_comando`:** 96 bits aleatorios generados con `crypto.getRandomValues`, porque `crypto.randomUUID` no existe por HTTP (S1).
- **Idempotencia:** un comando con un ID ya procesado y los mismos parámetros devuelve el **mismo resultado guardado**, sin aplicarse otra vez. Con el mismo ID y parámetros distintos se rechaza (`id_reutilizado`). El resultado guardado solo se devuelve a la sesión que envió el comando.
- **`version_esperada`:** la versión del estado que vio la pantalla. Si el estado cambió desde entonces, el comando nuevo se rechaza (`version_obsoleta`), la pantalla recibe la vista actual y la persona decide otra vez. Así nadie actúa sobre una situación que ya no existe.
- **Respuesta:** `resultado` con `ok` o con un código de error.
- **Pendientes:** la pantalla guarda los comandos sin respuesta y los reenvía con el mismo ID al reconectar (probado en S1 con el modo avión).

### Acciones del slice

| Superficie | Acciones |
|---|---|
| Jugador | `lanzar_dados`, `comprar`, `no_comprar`, `perdonar_arancel`, `hipotecar`, `levantar_hipoteca`, `proponer_acuerdo`, `responder_acuerdo`, `vender_emergencia`, `jugar_carta`, `descartar_carta`, `reclutar`, `mover`, `atacar`, `desistir_ataque`, `pedir_asilo`, `responder_asilo`, `terminar_turno` |
| Consola | `lanzar_por_jugador`, `pausar`, `reanudar`, `confirmar_cambio_dispositivo`, `mostrar_codigo_consola` |
| Lobby | `crear_sala`, `unirse`, `elegir_color`, `cambiar_idioma`, `iniciar_partida`, `reanudar_partida` |
| Anfitrión | `cambiar_modo_red`, `buscar_redes`, `conectar_red`, `configurar_red_propia` (FS-014) |

Los parámetros exactos de cada acción se definen en `packages/protocol` siguiendo las reglas FS-001 a FS-009; si alguna regla deja un parámetro sin definir, se documenta antes de programarlo.

## 5. Actualizaciones del host

Tras cada cambio de estado, cada pantalla recibe:

```json
{ "tipo": "actualizacion", "version": 43, "vista": { … }, "eventos": [ … ] }
```

- **`vista`:** la vista completa filtrada para esa pantalla. El estado es pequeño (24 países y 3 a 6 jugadores), así que enviarla entera es más simple y robusto que calcular diferencias. Se revisa si S2 o E5 miden un problema de tamaño.
- **`eventos`:** lo que acaba de pasar y esa pantalla puede ver, para animar y hacer sonar (dados, compra, conquista…). Se filtran por visibilidad igual que la vista.

## 6. Errores

- Cada error es un **código**; la pantalla lo traduce a su idioma (FS-009).
- **Errores genéricos donde haga falta:** un error nunca revela datos ajenos. Por ejemplo, una oferta comercial fallida devuelve `oferta_no_valida`, no «el otro jugador no tiene dinero». Al propio jugador sí se le puede decir `saldo_insuficiente` sobre su propio efectivo.
- Códigos base: `no_autorizado`, `fase_incorrecta`, `no_es_tu_turno`, `accion_no_valida`, `saldo_insuficiente`, `oferta_no_valida`, `version_obsoleta`, `id_reutilizado`, `version_incompatible`, `partida_en_pausa`.

## 7. Límites

- Mensajes de como máximo 64 KB; uno más grande cierra la conexión.
- Como máximo 20 mensajes por segundo por conexión; el exceso se descarta.
- Un mensaje mal formado devuelve un error sin cerrar la conexión (S1).

## 8. Estados de conexión en la interfaz

Cada pantalla distingue `conectando`, `sincronizada`, `comando_pendiente` y `desconectada`. Mientras hay un comando pendiente o no hay conexión, se bloquean las acciones nuevas y se muestra el estado.

## 9. Criterios de aceptación

- **AC-012.1** (antes AC-CMD-01): un duplicado con el mismo ID y los mismos parámetros devuelve el resultado guardado sin aplicarse otra vez, aunque la versión ya sea antigua. Un comando nuevo con `version_esperada` obsoleta se rechaza con `version_obsoleta`.
- **AC-012.2** (antes AC-CMD-03): dos comandos concurrentes incompatibles no gastan dos veces el mismo efectivo, tropa o país. Tras reiniciar el host se conserva la deduplicación. Reutilizar un ID con otros parámetros devuelve `id_reutilizado`.
- **AC-012.3** (antes AC-NET-02): un móvil suspendido 5 minutos recupera su vista sincronizada en menos de 5 s al reactivarse, sin perder la sesión ni recargar a mano.
- **AC-012.4:** si caduca una conexión vieja de un dispositivo que ya abrió otra, el dispositivo sigue apareciendo conectado.
- **AC-012.5** (antes AC-UX-01): con un comando pendiente o sin conexión, la pantalla bloquea acciones nuevas y lo indica; al reconectar, el comando pendiente se reenvía y se aplica una sola vez.
- **AC-012.6:** una pantalla con otra versión de protocolo recibe `version_incompatible` y no puede enviar comandos.
- **AC-012.7:** ningún mensaje de error contiene datos de visibilidad `propietario` o `partes_tratado` de otro jugador.
- **AC-012.8:** cambiar un mensaje en `packages/protocol` sin regenerar los tipos hace fallar la integración continua.
