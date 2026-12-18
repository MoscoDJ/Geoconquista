# Catálogo de contenido y gobierno editorial

| Campo | Valor |
|---|---|
| ID | FS-020 |
| Estado | **`APROBADO`** por el creador, 2026-12-17 (G3, D-42) |
| Fecha | 2026-12-17 |
| Fuentes | Plan de arranque §6.4 y §8.2 (AC-CONT-01, AC-MODE-01); `templates/card.md`; FS-001 §4 (cartas en la mano); FS-005 §4 (espionaje); FS-009 y D-30 (textos en español e inglés); D-36 (contenido del slice); `AGENTS.md` §6 |
| Aprobación | Creador, 2026-12-17 (G3, D-42) |

## 1. Qué es contenido

Todo lo que el juego **lee** y no está en el código:

| Contenido | Dónde vive | Formato |
|---|---|---|
| Mapa: países, bloques, vecindades | `packages/content/data/mapa.toml` | TOML |
| Geometría del mapa (dibujo) | `packages/content/data/mapa-geometria.json` | JSON generado desde Natural Earth (FS-003) |
| Parámetros (FS-008) | `packages/content/data/parametros.toml` | TOML |
| Cartas | `packages/content/data/cartas/<mazo>.toml` | TOML |
| Textos de la interfaz | `apps/client/src/i18n/es.json` y `en.json` | JSON |
| Frases del narrador | `packages/content/data/narrador.toml` | TOML, con la ruta de cada audio |

**Por qué TOML** para lo que se escribe a mano: se lee y se edita fácilmente, admite textos de varias líneas y comentarios, y Rust lo valida con los mismos tipos que el motor. Es lo más cómodo para quien quiera aportar cartas. Los textos de la interfaz van en JSON porque es lo que usan las bibliotecas de idiomas de la web.

## 2. Esquema de una carta

Sigue la plantilla `templates/card.md`:

```toml
[[carta]]
id = "CARD-correo-001"
mazo = "correo"
modos = ["familiar_u18", "familiar_18", "party_18", "party_extreme_18", "parejas_18"]
intensidad = 1
visibilidad = "propietario"          # se guarda en la mano: privada
estado_editorial = "aprobado"
revisado_por = "creador"
copias = 8
efecto = { tipo = "espionaje", objetivo = "pais_rival" }   # definido en FS-005 §4

[carta.texto.es]
titulo = "Filtración"
cuerpo = "Elige un país de un rival. Solo tú ves cuántas tropas tiene allí."

[carta.texto.en]
titulo = "The Leak"
cuerpo = "Choose a rival's country. Only you see how many troops it has."
```

- **`efecto`** es siempre una **referencia a un efecto definido en una spec aprobada**, con sus parámetros. Nunca código libre.
- **Efectos disponibles en el slice:** solo `espionaje` (FS-005 §4). Cada efecto nuevo necesita su spec antes de poder usarse en una carta.
- **Textos:** español e inglés obligatorios (D-30); el español es la referencia.

## 3. Mazos

- Cada casilla especial tiene su mazo (FS-002 §3). En el slice solo existe **Correo**, con **8 copias de «Filtración»** (`copias`, D-40).
- El motor baraja cada mazo con su generador con semilla al empezar la partida. El orden es de nivel `sistema` (FS-011).
- **Mazo agotado** (FS-001 §4, D-40): se barajan los descartes con el mismo generador y se forma un mazo nuevo. Si tampoco hay descartes, la casilla no tiene efecto.
- La partida solo carga cartas cuyos `modos` incluyen el modo elegido (AC-MODE-01).

## 4. Gobierno editorial

| Estado | Significado | Quién lo cambia |
|---|---|---|
| `borrador` | Escrita, sin revisar | Quien la escribe |
| `revisado` | Revisada por una persona distinta de quien la escribió | Revisor |
| `aprobado` | Puede entrar en una partida | El creador |

- Solo las cartas `aprobado`, **en los dos idiomas**, entran en una partida.
- **Regla del modo más estricto:** una carta que esté en varios modos se revisa con el criterio del más estricto que incluya. Lo de `familiar_u18` se revisa aparte (plan de arranque §6.4).
- **Contenido +18:** los mazos de `familiar_18`, `party_18`, `party_extreme_18` y `parejas_18` van en archivos separados y claramente etiquetados (DEC-12). Lo que aporte la comunidad pasa revisión editorial antes de entrar (`CONTRIBUTING.md`).
- **Límites de siempre:** nada de estereotipos étnicos, religiosos ni nacionales, ni líderes reales; en Verdad o Reto siempre se puede pasar, y ningún reto exige daño, alcohol obligatorio ni contacto no consentido.

## 5. Validación

El validador de contenido se ejecuta **en la integración continua y al arrancar el host**, y rechaza:

- una carta sin modo, sin texto en español o en inglés, o con un `estado_editorial` distinto de `aprobado` en un mazo de partida;
- un efecto que no esté definido en una spec;
- una carta de `familiar_u18` con intensidad mayor que 1;
- un país, bloque o vecindad del mapa que no cumpla FS-003 (24 países, 8 bloques de 3, bloques conectados);
- un parámetro que falte o esté fuera de rango.

## 6. Preguntas para el creador

1. ~~¿Mazo agotado?~~ Aprobado y añadido a FS-001 §4 (D-40).
2. ~~¿8 copias de «Filtración»?~~ Sí (D-40); el simulador dirá si hay que ajustarlo.

## 7. Criterios de aceptación

- **AC-020.1** (antes AC-CONT-01): el validador rechaza en la integración continua y al arrancar cualquier carta sin modo, sin `estado_editorial` `aprobado`, sin texto en español o en inglés, con un efecto no definido en una spec, o de `familiar_u18` con intensidad mayor que 1.
- **AC-020.2** (antes AC-MODE-01): en cada modo, la partida solo carga y roba cartas clasificadas para ese modo.
- **AC-020.3:** con la misma semilla, el orden de cada mazo es el mismo; al agotarse, los descartes se barajan con el mismo generador.
- **AC-020.4:** el orden de los mazos no aparece en ninguna vista (AC-011.2).
