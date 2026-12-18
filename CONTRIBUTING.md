# Cómo aportar a Geoconquista

¡Gracias por querer aportar! Geoconquista es un juego de estrategia geopolítica para jugar en persona, con un tablero en una pantalla grande, una tablet como consola y los móviles de los jugadores. Funciona en la red local, sin Internet.

## Antes de empezar

- **Código de conducta:** al participar aceptas el [código de conducta](CODE_OF_CONDUCT.md).
- **Licencias:** el código es AGPL-3.0-or-later y el contenido CC BY-SA 4.0 ([LICENCIAS.md](LICENCIAS.md)). Al aportar, aceptas que tu aportación se publique con esas licencias.
- **Estado del proyecto:** consulta [docs/README.md](docs/README.md), que indica la etapa actual y qué puertas están aprobadas.

## La regla principal: primero la documentación

**Si no está documentado y aprobado, no se implementa.** Las reglas del juego, las pantallas y la arquitectura se deciden en `docs/` antes de escribir código.

- **¿Quieres cambiar una regla, una cifra o una pantalla?** Abre un *issue* o un *pull request* que modifique el documento correspondiente de `docs/`. Cuando el creador lo apruebe, se implementa.
- **¿Encontraste un error?** Abre un *issue*. Si el error revela un comportamiento que ningún documento define, hay que documentarlo antes de corregirlo.
- **¿Quieres programar algo?** Busca primero la spec aprobada que lo pide (`docs/gameplay/`, `docs/ux/`…) y cita sus criterios de aceptación (`AC-###.#`) en tu *pull request*.
- **Las cifras del juego** (precios, ingresos, tropas…) están en [docs/gameplay/parameters.md](docs/gameplay/parameters.md) y en los datos de contenido, nunca en el código.

Las reglas completas para quien programa, también si usas agentes de IA, están en [AGENTS.md](AGENTS.md).

### Idiomas

La documentación está en español y en inglés. El español es la versión de referencia: cada documento `nombre.md` tiene su traducción `nombre.en.md`. Si cambias un documento, actualiza las dos versiones; si solo escribes en inglés, no pasa nada: indícalo en el *pull request* y se traduce al español durante la revisión. El juego es nativo en español y tiene todos sus textos también en inglés. Las **voces y las imágenes con texto** solo se producen en español: si quieres que la versión en inglés tenga narrador o imágenes en inglés, ¡tus aportaciones son bienvenidas! Ver [docs/product/localization.md](docs/product/localization.md).

## Entorno de desarrollo

Provisional hasta que se apruebe ADR-001 (`docs/decisions/ADR-001-stack-y-clientes.md`).

| Herramienta | Para qué | Versión probada | Comprobar |
|---|---|---|---|
| Rust estable (con `rustup`), con `rustfmt` y `clippy` | Servidor, motor de reglas y simulador | 1.100 | `rustc --version`, `cargo clippy --version`, `rustfmt --version` |
| Node.js LTS y pnpm | Pantallas web (tablero, consola y móvil) | Node 24, pnpm 12 | `node -v`, `pnpm -v` |
| JDK 17, Android SDK (`ANDROID_HOME`) y `adb` | Solo para compilar la app de la tablet | JDK 17, SDK 36–37 | `java -version`, `adb version`, `echo $ANDROID_HOME` |
| SQLite (línea de comandos, opcional) | Inspeccionar partidas guardadas | 3.50 | `sqlite3 --version` |

Si falta algo: `rustup component add rustfmt clippy` añade las herramientas de Rust, y `corepack enable pnpm` activa pnpm con Node. Para compilar para la Raspberry Pi hará falta además el destino `aarch64-unknown-linux-gnu`; se documentará con ADR-002.

## Firma tus commits (DCO)

Usamos el [Developer Certificate of Origin](DCO): con cada commit certificas que tienes derecho a aportar ese trabajo bajo la licencia del proyecto. Firma cada commit con:

```bash
git commit -s -m "Descripción del cambio"
```

Eso añade una línea `Signed-off-by: Tu Nombre <tu@correo>` al mensaje. Los *pull requests* sin esa línea en todos sus commits no se pueden fusionar.

## Contenido: cartas, retos y textos

- Cada carta sigue la plantilla [docs/templates/card.md](docs/templates/card.md), con sus modos y su estado editorial.
- Nada de estereotipos étnicos, religiosos ni nacionales, ni líderes políticos reales.
- En Verdad o Reto siempre se puede pasar, y ningún reto exige daño, alcohol obligatorio ni contacto no consentido.
- **Contenido +18:** las aportaciones para los modos `familiar_18`, `party_18`, `party_extreme_18` y `parejas_18` pasan revisión editorial antes de entrar. El contenido de `familiar_u18` debe ser apto para menores.

## Arte y audio

- Los activos definitivos van en `assets/` con su entrada en `assets/manifest.json`: origen, herramienta, fecha, ediciones y licencia.
- Si usaste una herramienta de IA, indica cuál, el modelo y el prompt, y confirma que sus condiciones permiten publicarlo con la licencia del proyecto.
- No uses material de terceros protegido, ni el estilo identificable de un artista vivo.

## Seguridad

Nunca incluyas claves de API ni secretos en el código, la documentación o los commits. Van en `.env`, que está ignorado por git.
