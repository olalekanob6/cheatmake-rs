# cheatmaker-rs

**Convierte tus apuntes en chuletas listas para recortar.** Genera una hoja A4 en PDF con una cuadrícula de celdas (por defecto **5×6 cm**) y calcula automáticamente, celda a celda, **el mayor tamaño de letra que cabe** en cada una.

```
✅ 4 temas → 1 hoja(s) A4 · 3×4 = 12 celdas/hoja (5×6 cm)
Letra exacta por celda: 8.4–9.7 pt (búsqueda binaria)
PDF: chuletas.pdf
```

## ¿Por qué?

Una chuleta útil maximiza el texto que cabe en un trocito de papel. Ajustar la fuente a mano en un editor es un tormento; `cheatmaker-rs` lo hace solo y con precisión real: **mide el texto con las métricas del propio TTF** (via [`ab_glyph`]) y luego **incrusta esa misma fuente en el PDF** (via [`printpdf`]), así que el tamaño calculado es exactamente el que sale impreso. Nada de "a ojo".

## Instalación

Requiere Rust (https://rustup.rs) y las fuentes DejaVu (habitual en casi todas las distros):

```bash
# Debian/Ubuntu
sudo apt install libfontconfig1-dev fonts-dejavu-core   # solo si faltan las fuentes

cargo install --path .    # o: cargo build --release
```

## Uso

```bash
cheatmaker-rs temas.txt -o chuletas.pdf
```

El archivo de entrada separa cada tema con una línea que contenga solo `---`. La **primera línea de cada tema se usa como título** (en negrita, con separación) y el resto es el cuerpo:

```text
TEMA 1 · Fotosíntesis
La fotosíntesis convierte CO2 + H2O en glucosa y O2 usando energía luminosa.
Fase lumínica (tilacoides): fotolisis del agua, fotofosforilación.
...
---
TEMA 2 · Leyes de Newton
1ª Ley (inercia): un cuerpo mantiene su estado si la fuerza neta es cero.
...
```

### Opciones

| Opción | Por defecto | Descripción |
|---|---|---|
| `-o, --out <fichero>` | `chuletas.pdf` | PDF de salida |
| `--cell <WxH>` | `5x6` | Tamaño de celda en **cm** |
| `--margin <mm>` | `10` | Margen de la hoja A4 |
| `--min-pt <pt>` | `4` | Tamaño mínimo de letra; si un tema no cabe ni así, se trunca por abajo |
| `--no-title` | — | No tratar la primera línea como título |
| `-h, --help` | — | Ayuda |

Ejemplos:

```bash
# Chuletas más grandes: 8×5 cm, sin margen
cheatmaker-rs temas.txt --cell 8x5 --margin 0

# Letra mínima más generosa para que siempre sea legible
cheatmaker-rs temas.txt --min-pt 6
```

Con celdas de 5×6 cm y margen de 10 mm salen **12 chuletas por hoja** (3×4). Si hay más temas que celdas, se generan hojas adicionales automáticamente.

## Cómo funciona (la parte interesante)

1. **Divide** el archivo en temas (`---`).
2. Para cada tema hace una **búsqueda binaria** del tamaño de letra: prueba un punto (pt), parte el texto en líneas con medición real de anchos de glifo (greedy word-wrap respeta tus saltos de línea), suma las alturas de línea y comprueba si cabe en la celda. Si cabe sube, si no baja. ~24 iteraciones, precisión de 0.1 pt.
3. Coloca cada tema en su celda: título en **DejaVu Sans Bold**, cuerpo en DejaVu Sans, borde punteado gris para recortar y numeración de celda.
4. Escribe el PDF A4 con las fuentes TTF incrustadas (Type0/Identity-H, texto seleccionable y buscable).

> Un detalle que costó sangre: intercalar operaciones de dibujo dentro de un bloque de texto `BT…ET` es ilegal en PDF y los visores se callan la boca omitiendo el texto. Cada línea va en su propia sección de texto.

## Licencia

MIT
