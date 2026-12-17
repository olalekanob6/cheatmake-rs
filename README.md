# cheatmaker-rs

Convierte tus apuntes en tarjetas de estudio listas para recortar. Genera un PDF A4 con celdas de **5 × 6 cm** y ajusta automáticamente el tamaño de letra de cada tema.

## Uso rápido

```bash
cheatmaker-rs temas.txt -o tarjetas.pdf
```

Separa los temas con una línea que contenga solo `---`. La primera línea de cada tema es su título. Con la configuración predeterminada caben 12 tarjetas por hoja A4 (3 × 4); si hay más, se crean hojas adicionales.

Prueba con el [archivo de ejemplo](temas.txt).

## Instalación

Necesitas Rust y Cargo (edición 2021) y las fuentes DejaVu Sans y DejaVu Sans Bold.

### Arch Linux

```bash
sudo pacman -S --needed rust dejavu-fonts
git clone https://github.com/olalekanob6/cheatmaker-rs.git
cd cheatmaker-rs
cargo install --path .
```

Asegúrate de que `~/.cargo/bin` esté en tu `PATH`. También puedes instalar el paquete local mediante el `PKGBUILD` incluido: ejecuta `makepkg -si` desde la raíz del proyecto.

### Otras distribuciones Linux

Instala Rust con [rustup](https://rustup.rs/) y las fuentes DejaVu mediante el gestor de paquetes de tu distribución. Clona el repositorio y ejecuta:

```bash
cargo build --release
./target/release/cheatmaker-rs temas.txt -o tarjetas.pdf
```

## Formato de los apuntes

```text
Fotosíntesis
La fotosíntesis convierte CO2 y agua en glucosa y oxígeno utilizando energía luminosa.
---
Leyes de Newton
Primera ley: un cuerpo mantiene su estado si la fuerza neta es cero.
```

## Opciones

| Opción | Valor predeterminado | Descripción |
|---|---:|---|
| `-o`, `--out <archivo>` | `chuletas.pdf` | Ruta del PDF de salida. |
| `--cell <ancho>x<alto>` | `5x6` | Tamaño de celda en centímetros. |
| `--margin <mm>` | `10` | Margen de la hoja A4 en milímetros. |
| `--min-pt <pt>` | `4` | Tamaño mínimo de letra. |
| `--no-title` | — | Usa todo el tema como cuerpo. |
| `-h`, `--help` | — | Muestra la ayuda. |

```bash
cheatmaker-rs temas.txt --cell 8x5 --margin 0
cheatmaker-rs temas.txt --no-title
cheatmaker-rs temas.txt --min-pt 6 -o salida.pdf
```

## Cómo funciona

1. Divide los apuntes en temas utilizando el separador.
2. Ajusta el tamaño de letra mediante una búsqueda binaria y mide los glifos de DejaVu Sans.
3. Genera un PDF con fuentes incrustadas y líneas de corte.

Revisa la salida antes de imprimir: los temas demasiado largos pueden necesitar dividirse o utilizar celdas mayores.

## Contribuir

Issues y pull requests son bienvenidos. Si te sirve para estudiar, deja una estrella para que otros estudiantes lo encuentren.

## Licencia

MIT.
