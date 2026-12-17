# cheatmaker-rs

Convierte apuntes en chuletas listas para recortar. Genera un PDF A4 con una cuadrícula de celdas y calcula el mayor tamaño de letra que cabe en cada tema.

## Requisitos

- Rust y Cargo (edición 2021).
- Fuentes DejaVu Sans y DejaVu Sans Bold.

## Instalación en Arch Linux

### Desde el código

Instala las dependencias y compila el ejecutable:

```bash
sudo pacman -S --needed rust dejavu-fonts
git clone https://github.com/olalekanob6/cheatmaker-rs.git
cd cheatmaker-rs
cargo build --release
./target/release/cheatmaker-rs --help
```

Para instalarlo en `~/.cargo/bin`:

```bash
cargo install --path .
```

Asegúrate de que `~/.cargo/bin` esté en tu `PATH`.

### Como paquete local de Arch

El repositorio incluye un `PKGBUILD` para crear e instalar un paquete con `makepkg`:

```bash
git clone https://github.com/olalekanob6/cheatmaker-rs.git
cd cheatmaker-rs
makepkg -si
```

`makepkg -si` compila el paquete y pide instalarlo con `pacman`. Para actualizarlo, descarga los cambios del repositorio y ejecuta de nuevo `makepkg -si`.

## Compilar desde el código en otras distribuciones

Instala Rust con [rustup](https://rustup.rs/) y las fuentes DejaVu con el gestor de paquetes de tu distribución. Después, desde la raíz del proyecto:

```bash
cargo build --release
./target/release/cheatmaker-rs temas.txt -o chuletas.pdf
```

También puedes instalarlo para tu usuario con `cargo install --path .`.

## Uso

```bash
cheatmaker-rs temas.txt -o chuletas.pdf
```

Separa los temas con una línea que contenga solo `---`. La primera línea de cada tema se usa como título en negrita; el resto es el cuerpo.

```text
TEMA 1 · Fotosíntesis
La fotosíntesis convierte CO2 + H2O en glucosa y O2 usando energía luminosa.
Fase lumínica (tilacoides): fotólisis del agua y fotofosforilación.
---
TEMA 2 · Leyes de Newton
Primera ley (inercia): un cuerpo mantiene su estado si la fuerza neta es cero.
```

### Opciones

| Opción | Valor predeterminado | Descripción |
|---|---:|---|
| `-o`, `--out <archivo>` | `chuletas.pdf` | Ruta del PDF de salida. |
| `--cell <ancho>x<alto>` | `5x6` | Tamaño de celda en centímetros. |
| `--margin <mm>` | `10` | Margen de la hoja A4 en milímetros. |
| `--min-pt <pt>` | `4` | Tamaño mínimo de letra. |
| `--no-title` | — | Usa todo el tema como cuerpo, sin título separado. |
| `-h`, `--help` | — | Muestra la ayuda. |

Ejemplos:

```bash
# Celdas de 8 × 5 cm, sin margen
cheatmaker-rs temas.txt --cell 8x5 --margin 0

# No reservar la primera línea como título
cheatmaker-rs temas.txt --no-title

# Especificar un tamaño mínimo de letra mayor
cheatmaker-rs temas.txt --min-pt 6 -o salida.pdf
```

Con celdas de 5 × 6 cm y margen de 10 mm caben 12 temas por hoja A4 (3 × 4). Si hay más temas, se crean hojas adicionales.

## Cómo funciona

1. Divide el archivo en temas usando `---`.
2. Ajusta el tamaño de letra con una búsqueda binaria y mide los glifos de DejaVu Sans.
3. Dibuja títulos, texto y líneas de corte en el PDF, incrustando las fuentes para conservar el diseño.

## Licencia

MIT
