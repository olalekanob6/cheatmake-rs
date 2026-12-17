use ab_glyph::FontVec;
use printpdf::{
    Color, FontId, Line, LineDashPattern, LinePoint, Mm, Op, ParsedFont, PdfDocument, PdfPage,
    PdfSaveOptions, Point, Pt, Rgb, TextItem,
};
use std::path::PathBuf;
use std::process::exit;

const MM: f64 = 2.834645669; // pt por mm
const LINE_H: f64 = 1.18; // interlineado relativo
const PAD_MM: f64 = 1.2; // padding interno de la celda
const GAP_MM: f64 = 1.0; // separación título/cuerpo
const MAX_PT: f64 = 20.0;

/// Busca DejaVu en el sistema
fn find_font(bold: bool) -> Vec<u8> {
    let name = if bold { "DejaVuSans-Bold.ttf" } else { "DejaVuSans.ttf" };
    let dirs = [
        "/usr/share/fonts/truetype/dejavu",
        "/usr/share/fonts/dejavu",
        "/usr/share/fonts/TTF",
        "/usr/share/fonts",
    ];
    for d in dirs {
        let p = PathBuf::from(d).join(name);
        if p.exists() {
            return std::fs::read(&p).expect("no se pudo leer la fuente");
        }
    }
    eprintln!("No encontré {name}. Instala fonts-dejavu.");
    exit(1);
}

/// Ancho de un texto en pt con la fuente dada a `size` pt
fn text_width<F: ab_glyph::Font>(font: &F, text: &str, size: f64) -> f64 {
    let scale = size / font.units_per_em().unwrap() as f64;
    text.chars()
        .map(|c| font.h_advance_unscaled(font.glyph_id(c)) as f64 * scale)
        .sum()
}

/// Salto de línea greedy que respeta los \n del usuario
fn wrap<F: ab_glyph::Font>(font: &F, text: &str, size: f64, max_w: f64) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.split('\n') {
        if para.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut cur = String::new();
        for word in para.split(' ') {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if text_width(font, &cand, size) <= max_w || cur.is_empty() {
                cur = cand;
            } else {
                lines.push(cur);
                cur = word.to_string();
            }
        }
        lines.push(cur);
    }
    lines
}

/// Altura total (pt) del contenido de la celda a un tamaño dado
fn cell_height<F: ab_glyph::Font>(bold: &F, reg: &F, body: &str, title: &str, size: f64, max_w: f64, with_title: bool) -> f64 {
    let mut h = 0.0;
    if with_title && !title.is_empty() {
        h += wrap(bold, title, size, max_w).len() as f64 * size * LINE_H + GAP_MM * MM;
    }
    h += wrap(reg, body, size, max_w).len() as f64 * size * LINE_H;
    h
}

/// Búsqueda binaria del mayor tamaño de letra (pt) que cabe en la celda
fn fit_font<F: ab_glyph::Font>(bold: &F, reg: &F, body: &str, title: &str, max_w: f64, max_h: f64, min_pt: f64, with_title: bool) -> f64 {
    let mut lo = min_pt;
    let mut hi = MAX_PT;
    let mut best = min_pt;
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if cell_height(bold, reg, body, title, mid, max_w, with_title) <= max_h {
            best = mid;
            lo = mid;
        } else {
            hi = mid;
        }
        if hi - lo < 0.1 {
            break;
        }
    }
    best
}

struct Args {
    input: PathBuf,
    out: PathBuf,
    cell_w: f64, // mm
    cell_h: f64, // mm
    margin: f64, // mm
    min_pt: f64,
    title: bool,
}

fn die(msg: &str) -> ! {
    eprintln!("error: {msg}");
    exit(1);
}

fn parse_args() -> Args {
    let mut a = Args {
        input: PathBuf::new(),
        out: "chuletas.pdf".into(),
        cell_w: 50.0,
        cell_h: 60.0,
        margin: 10.0,
        min_pt: 4.0,
        title: true,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-o" | "--out" => a.out = it.next().unwrap_or_else(|| die("falta la ruta tras -o")).into(),
            "--cell" => {
                let v = it.next().unwrap_or_else(|| die("falta WxH tras --cell"));
                let p: Vec<f64> = v.split('x').map(|s| s.parse().unwrap_or(f64::NAN)).collect();
                if p.len() != 2 || p.iter().any(|n| !n.is_finite() || *n <= 0.0) {
                    die("formato inválido para --cell; usa dimensiones positivas, por ejemplo 5x6");
                }
                a.cell_w = p[0] * 10.0;
                a.cell_h = p[1] * 10.0;
            }
            "--margin" => a.margin = it.next().unwrap_or_else(|| die("falta el valor tras --margin")).parse().unwrap_or_else(|_| die("--margin debe ser un número entre 0 y 148.5")),
            "--min-pt" => a.min_pt = it.next().unwrap_or_else(|| die("falta el valor tras --min-pt")).parse().unwrap_or_else(|_| die("--min-pt debe ser un número mayor que 0 y menor o igual a 20")),
            "--no-title" => a.title = false,
            "-h" | "--help" => {
                println!(
                    "cheatmaker-rs — convierte temas en chuletas 5×6 cm en hoja A4\n\n\
                     USO: cheatmaker-rs temas.txt [-o salida.pdf] [--cell 5x6] [--margin 10] [--min-pt 4] [--no-title]\n\n\
                     Los temas se separan con una línea que contenga solo ---\n\
                     La primera línea de cada tema se usa como título (negrita).\n\
                     Busca por búsqueda binaria el mayor tamaño de letra que cabe en cada celda."
                );
                exit(0);
            }
            s if !s.starts_with('-') && a.input.as_os_str().is_empty() => a.input = s.into(),
            s => die(&format!("argumento desconocido: {s}")),
        }
    }
    if a.input.as_os_str().is_empty() {
        die("falta el archivo de entrada. Ej: cheatmaker-rs temas.txt");
    }
    if !a.margin.is_finite() || !(0.0..=148.5).contains(&a.margin) {
        die("--margin debe estar entre 0 y 148.5 mm");
    }
    if !a.min_pt.is_finite() || a.min_pt <= 0.0 || a.min_pt > MAX_PT {
        die("--min-pt debe ser mayor que 0 y menor o igual a 20");
    }
    if a.cell_w + 2.0 * a.margin > 210.0 || a.cell_h + 2.0 * a.margin > 297.0 {
        die("la celda y sus márgenes deben caber dentro de la hoja A4");
    }
    a
}

fn m(v: f64) -> Mm {
    Mm(v as f32)
}

fn gray(v: f64) -> Color {
    let v = v as f32;
    Color::Rgb(Rgb { r: v, g: v, b: v, icc_profile: None })
}

fn text_ops(font: &FontId, x_mm: f64, y_mm: f64, size_pt: f64, line: &str) -> Vec<Op> {
    // cada línea va en su propia sección BT...ET (no se puede intercalar dibujo dentro de un BT)
    vec![
        Op::StartTextSection,
        Op::SetTextCursor { pos: Point::new(m(x_mm), m(y_mm)) },
        Op::SetFontSize { font: font.clone(), size: Pt(size_pt as f32) },
        Op::WriteText { font: font.clone(), items: vec![TextItem::Text(line.to_string())] },
        Op::EndTextSection,
    ]
}

fn main() {
    let args = parse_args();
    let raw = match std::fs::read_to_string(&args.input) {
        Ok(r) => r,
        Err(e) => die(&format!("no pude leer {}: {e}", args.input.display())),
    };

    // 1. dividir en temas
    let mut temas: Vec<String> = Vec::new();
    let mut cur = String::new();
    for line in raw.split('\n') {
        if line.trim() == "---" {
            if !cur.trim().is_empty() {
                temas.push(cur.clone());
            }
            cur.clear();
        } else {
            cur.push_str(line);
            cur.push('\n');
        }
    }
    if !cur.trim().is_empty() {
        temas.push(cur);
    }

    if temas.is_empty() {
        die("el archivo no contiene temas (sepáralos con ---)");
    }

    // 2. fuentes: medición (ab_glyph) y render (printpdf) usan el mismo TTF,
    //    así que la "letra exacta" es realmente exacta
    let reg_bytes = find_font(false);
    let bold_bytes = find_font(true);
    let reg_m = FontVec::try_from_vec(reg_bytes.clone()).unwrap();
    let bold_m = FontVec::try_from_vec(bold_bytes.clone()).unwrap();

    // 3. geometría de la hoja
    let avail_w = 210.0 - 2.0 * args.margin;
    let avail_h = 297.0 - 2.0 * args.margin;
    let cols = (avail_w / args.cell_w).floor().max(1.0) as usize;
    let rows = (avail_h / args.cell_h).floor().max(1.0) as usize;
    let per_sheet = cols * rows;

    let inner_w = (args.cell_w - 2.0 * PAD_MM) * MM;
    let inner_h = (args.cell_h - 2.0 * PAD_MM) * MM;

    // 4. ajustar la letra de cada celda
    struct Celda {
        lineas_titulo: Vec<String>,
        lineas: Vec<String>,
        pt: f64,
    }
    let mut celdas: Vec<Celda> = Vec::new();
    for t in &temas {
        let t = t.trim();
        let (titulo, cuerpo) = if args.title {
            let mut it = t.splitn(2, '\n');
            (it.next().unwrap_or("").to_string(), it.next().unwrap_or("").to_string())
        } else {
            (String::new(), t.to_string())
        };
        let pt = fit_font(&bold_m, &reg_m, &cuerpo, &titulo, inner_w, inner_h, args.min_pt, args.title);
        celdas.push(Celda {
            lineas_titulo: if titulo.is_empty() { vec![] } else { wrap(&bold_m, &titulo, pt, inner_w) },
            lineas: wrap(&reg_m, &cuerpo, pt, inner_w),
            pt,
        });
    }

    // 5. generar el PDF
    let mut doc = PdfDocument::new("Chuletas A4");
    let reg_pdf = ParsedFont::from_bytes(&reg_bytes, 0, &mut Vec::new()).unwrap();
    let bold_pdf = ParsedFont::from_bytes(&bold_bytes, 0, &mut Vec::new()).unwrap();
    let reg_id = doc.add_font(&reg_pdf);
    let bold_id = doc.add_font(&bold_pdf);

    let mut pages = Vec::new();
    let n_sheets = (celdas.len() + per_sheet - 1) / per_sheet;
    for sheet in 0..n_sheets {
        let mut ops: Vec<Op> = Vec::new();
        for (i, celda) in celdas[sheet * per_sheet..].iter().enumerate().take(per_sheet) {
            let col = (i % cols) as f64;
            let row = (i / cols) as f64;
            let x0 = args.margin + col * args.cell_w;
            let x1 = x0 + args.cell_w;
            let y_top = 297.0 - args.margin - row * args.cell_h; // borde superior de la celda
            let y0 = y_top - args.cell_h; // borde inferior

            // borde punteado (dos líneas: horizontales y verticales)
            let lines = [
                (x0, y0, x1, y0),
                (x0, y_top, x1, y_top),
                (x0, y0, x0, y_top),
                (x1, y0, x1, y_top),
            ];
            ops.push(Op::SetOutlineColor { col: gray(0.72) });
            ops.push(Op::SetOutlineThickness { pt: Pt(0.2) });
            ops.push(Op::SetLineDashPattern {
                dash: LineDashPattern { offset: 0, dash_1: Some(2), dash_2: Some(2), ..Default::default() },
            });
            for (ax, ay, bx, by) in lines {
                ops.push(Op::DrawLine {
                    line: Line {
                        points: vec![
                            LinePoint { p: Point::new(m(ax), m(ay)), bezier: false },
                            LinePoint { p: Point::new(m(bx), m(by)), bezier: false },
                        ],
                        is_closed: false,
                    },
                });
            }

            // texto, de arriba a abajo (todo en mm; los pt solo para el tamaño)
            let pt_mm = celda.pt / MM; // alto de la letra en mm
            let lh_mm = celda.pt * LINE_H / MM; // interlineado en mm
            let mut y = y_top - PAD_MM;
            if !celda.lineas_titulo.is_empty() {
                y -= pt_mm;
                for l in &celda.lineas_titulo {
                    if !l.is_empty() {
                        ops.extend(text_ops(&bold_id, x0 + PAD_MM, y, celda.pt, l));
                    }
                    y -= lh_mm;
                }
                y -= GAP_MM;
            }
            for l in &celda.lineas {
                y -= pt_mm;
                if !l.is_empty() {
                    ops.extend(text_ops(&reg_id, x0 + PAD_MM, y, celda.pt, l));
                }
                y -= lh_mm - pt_mm;
            }

            // número de celda
            ops.extend(text_ops(&reg_id, x1 - PAD_MM - 3.5, y0 + 1.0, 5.0, &(sheet * per_sheet + i + 1).to_string()));
        }
        pages.push(PdfPage::new(Mm(210.0), Mm(297.0), ops));
    }

    let bytes = doc.with_pages(pages).save(&PdfSaveOptions::default(), &mut Vec::new());
    if let Err(e) = std::fs::write(&args.out, bytes) {
        die(&format!("no pude escribir {}: {e}", args.out.display()));
    }

    // 6. resumen
    let min = celdas.iter().map(|c| c.pt).fold(f64::INFINITY, f64::min);
    let max = celdas.iter().map(|c| c.pt).fold(0.0, f64::max);
    println!(
        "✅ {} temas → {} hoja(s) A4 · {}×{} = {} celdas/hoja ({}×{} cm)\n\
           Letra exacta por celda: {:.1}–{:.1} pt (búsqueda binaria)\n\
           PDF: {}",
        celdas.len(),
        n_sheets,
        cols,
        rows,
        per_sheet,
        args.cell_w / 10.0,
        args.cell_h / 10.0,
        min,
        max,
        args.out.display()
    );
}
