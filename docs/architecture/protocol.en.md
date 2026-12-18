# Protocol

> This is the English translation of [protocol.md](protocol.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-012 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | ADR-001 (approved) and S1 findings; startup plan §6.3 (authority, reconnection, UX states) and §8.2; FS-011 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. Transport

- **HTTP** serves the screens (files embedded in the executable) and the QR.
- **WebSocket** at `/ws`: one connection per screen, with text messages in **JSON**.
- **Single definition:** the messages are defined in Rust (`packages/protocol`) and their TypeScript types are generated automatically. Continuous integration checks that the generated types are up to date (ADR-001).
- **Names in the JSON:** in Spanish and `snake_case` (`lanzar_dados`, `version_esperada`), the same as the data identifiers in `parameters.md`. The `tipo` field distinguishes each message.

## 2. Protocol version

- Each screen sends its `version_protocolo` when it connects.
- If it does not match the host's, the host responds `version_incompatible` and the screen asks to be updated. This happens above all to the tablet app, which is installed separately.

## 3. Lifecycle of a connection

1. The screen opens the WebSocket and sends `hola` with its protocol version, its session token (if it has one), its language and its device ID.
2. The host responds `bienvenida` with the **full view** for its role (FS-011 §6) and the state version. On reconnecting, the full view is always sent, never a diff.
3. **Current connection:** if the same device opens a new connection, the previous one stops counting. When that old connection expires, it does not change the device's state (S1 finding).
4. **Heartbeat:** the screen sends `ping` every 3 s. With no `pong` within 10 s, it considers the connection dead and reconnects.
5. **Reconnection:** it waits 0.3 s and doubles the wait on each attempt, up to a maximum of 5 s. It reconnects immediately when it returns to the foreground or when the network comes back.

## 4. Commands

Everything a screen requests is a command:

```json
{ "tipo": "comando", "id_comando": "…", "version_esperada": 42, "accion": { "tipo": "comprar", "pais": "BRA" } }
```

- **`id_comando`:** 96 random bits generated with `crypto.getRandomValues`, because `crypto.randomUUID` does not exist over HTTP (S1).
- **Idempotency:** a command with an ID that was already processed and the same parameters returns the **same saved result**, without being applied again. With the same ID and different parameters, it is rejected (`id_reutilizado`). The saved result is only returned to the session that sent the command.
- **`version_esperada`:** the version of the state that the screen saw. If the state has changed since then, the new command is rejected (`version_obsoleta`), the screen receives the current view and the person decides again. That way nobody acts on a situation that no longer exists.
- **Response:** `resultado` with `ok` or with an error code.
- **Pending commands:** the screen keeps the commands that have no response and resends them with the same ID on reconnecting (tested in S1 with airplane mode).

### Slice actions

| Surface | Actions |
|---|---|
| Player | `lanzar_dados`, `comprar`, `no_comprar`, `perdonar_arancel`, `hipotecar`, `levantar_hipoteca`, `proponer_acuerdo`, `responder_acuerdo`, `vender_emergencia`, `jugar_carta`, `descartar_carta`, `reclutar`, `mover`, `atacar`, `desistir_ataque`, `pedir_asilo`, `responder_asilo`, `terminar_turno` |
| Console | `lanzar_por_jugador`, `pausar`, `reanudar`, `confirmar_cambio_dispositivo`, `mostrar_codigo_consola` |
| Lobby | `crear_sala`, `unirse`, `elegir_color`, `cambiar_idioma`, `iniciar_partida`, `reanudar_partida` |
| Host operator | `cambiar_modo_red`, `buscar_redes`, `conectar_red`, `configurar_red_propia` (FS-014) |

The exact parameters of each action are defined in `packages/protocol` following rules FS-001 to FS-009; if a rule leaves a parameter undefined, it is documented before it is programmed.

## 5. Updates from the host

After each state change, each screen receives:

```json
{ "tipo": "actualizacion", "version": 43, "vista": { … }, "eventos": [ … ] }
```

- **`vista`:** the full view filtered for that screen. The state is small (24 countries and 3 to 6 players), so sending it whole is simpler and more robust than computing differences. This is reviewed if S2 or E5 measure a size problem.
- **`eventos`:** what just happened and that screen can see, to animate it and play sounds (dice, purchase, conquest…). They are filtered by visibility in the same way as the view.

## 6. Errors

- Each error is a **code**; the screen translates it into its language (FS-009).
- **Generic errors where needed:** an error never reveals other people's data. For example, a failed trade offer returns `oferta_no_valida`, not “the other player has no money”. The player themselves can be told `saldo_insuficiente` about their own cash.
- Base codes: `no_autorizado`, `fase_incorrecta`, `no_es_tu_turno`, `accion_no_valida`, `saldo_insuficiente`, `oferta_no_valida`, `version_obsoleta`, `id_reutilizado`, `version_incompatible`, `partida_en_pausa`.

## 7. Limits

- Messages of at most 64 KB; a larger one closes the connection.
- At most 20 messages per second per connection; the excess is discarded.
- A malformed message returns an error without closing the connection (S1).

## 8. Connection states in the interface

Each screen distinguishes `conectando`, `sincronizada`, `comando_pendiente` and `desconectada`. While there is a pending command or there is no connection, new actions are blocked and the state is shown.

## 9. Acceptance criteria

- **AC-012.1** (formerly AC-CMD-01): a duplicate with the same ID and the same parameters returns the saved result without being applied again, even if the version is already old. A new command with an obsolete `version_esperada` is rejected with `version_obsoleta`.
- **AC-012.2** (formerly AC-CMD-03): two incompatible concurrent commands do not spend the same cash, troop or country twice. After the host restarts, the deduplication is preserved. Reusing an ID with other parameters returns `id_reutilizado`.
- **AC-012.3** (formerly AC-NET-02): a phone suspended for 5 minutes recovers its synchronized view in less than 5 s when it wakes up, without losing the session or reloading by hand.
- **AC-012.4:** if an old connection of a device that has already opened another one expires, the device still appears as connected.
- **AC-012.5** (formerly AC-UX-01): with a pending command or with no connection, the screen blocks new actions and shows it; on reconnecting, the pending command is resent and applied only once.
- **AC-012.6:** a screen with another protocol version receives `version_incompatible` and cannot send commands.
- **AC-012.7:** no error message contains another player's data with `propietario` or `partes_tratado` visibility.
- **AC-012.8:** changing a message in `packages/protocol` without regenerating the types makes continuous integration fail.
