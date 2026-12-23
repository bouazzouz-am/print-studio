use krilla::Document;
use krilla::color::rgb;
use krilla::geom::Point;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::text::{Font, TextDirection};
use pdf_spike::{Block, Case, Cell, contains_arabic, load_cases, read_font, write_pdf};
use std::sync::Arc;

const PAGE_W: f32 = 595.276;
const PAGE_H: f32 = 841.89;
const MARGIN: f32 = 40.0;
const CONTENT_W: f32 = PAGE_W - 2.0 * MARGIN;

struct Fonts {
    latin: Font,
    latin_bold: Font,
    arabic: Font,
    arabic_bold: Font,
}

fn load_font(name: &str) -> Font {
    let data = read_font(name);
    Font::new(Arc::new(data).into(), 0).unwrap_or_else(|| panic!("parse font {name}"))
}

fn line_advance(size: f32) -> f32 {
    size * 1.2 + 2.5
}

fn baseline(y_top: f32, size: f32) -> f32 {
    y_top + size * 0.95
}

fn draw_line(
    surface: &mut krilla::surface::Surface,
    font: &Font,
    text: &str,
    size: f32,
    x: f32,
    y_top: f32,
) {
    surface.draw_text(
        Point::from_xy(x, baseline(y_top, size)),
        font.clone(),
        size,
        text,
        false,
        TextDirection::Auto,
    );
}

fn cell_lines(cell: &Cell) -> usize {
    if cell.single.is_some() {
        1
    } else {
        (cell.ar.is_some() as usize + cell.fr.is_some() as usize).max(1)
    }
}

fn row_height(cells: &[Cell]) -> f32 {
    let lines = cells.iter().map(cell_lines).max().unwrap_or(1) as f32;
    lines * 10.5 + 5.0
}

fn draw_cell(
    surface: &mut krilla::surface::Surface,
    fonts: &Fonts,
    cell: &Cell,
    x: f32,
    y_top: f32,
    bold: bool,
) {
    let size = 8.0;
    let mut line_idx = 0usize;
    if let Some(single) = &cell.single {
        let font = if bold { &fonts.latin_bold } else { &fonts.latin };
        draw_line(surface, font, single, size, x + 2.0, y_top + 2.0 + line_idx as f32 * 10.5);
        line_idx += 1;
    } else {
        if let Some(ar) = &cell.ar {
            let font = if bold { &fonts.arabic_bold } else { &fonts.arabic };
            draw_line(surface, font, ar, size, x + 2.0, y_top + 2.0 + line_idx as f32 * 10.5);
            line_idx += 1;
        }
        if let Some(fr) = &cell.fr {
            let font = if bold { &fonts.latin_bold } else { &fonts.latin };
            draw_line(surface, font, fr, size, x + 2.0, y_top + 2.0 + line_idx as f32 * 10.5);
            line_idx += 1;
        }
    }
    let _ = line_idx;
}

#[allow(clippy::too_many_arguments)]
fn draw_table(
    surface: &mut krilla::surface::Surface,
    fonts: &Fonts,
    headers: &[Cell],
    rows: &[Vec<Cell>],
    rtl: bool,
    y: &mut f32,
) {
    let n = headers.len();
    let fractions = [0.58, 0.08, 0.10, 0.12, 0.12];
    let widths: Vec<f32> = (0..n)
        .map(|i| CONTENT_W * fractions.get(i).copied().unwrap_or(0.1))
        .collect();
    let mut xs = vec![0.0_f32; n];
    if rtl {
        let mut right = MARGIN + CONTENT_W;
        for i in 0..n {
            xs[i] = right - widths[i];
            right -= widths[i];
        }
    } else {
        let mut left = MARGIN;
        for i in 0..n {
            xs[i] = left;
            left += widths[i];
        }
    }
    let header_h = row_height(headers);
    for i in 0..n {
        draw_cell(surface, fonts, &headers[i], xs[i], *y, true);
    }
    *y += header_h;
    for row in rows {
        let rh = row_height(row);
        for i in 0..n {
            if let Some(cell) = row.get(i) {
                draw_cell(surface, fonts, cell, xs[i], *y, false);
            }
        }
        *y += rh;
    }
    *y += 6.0;
}

fn draw_blocks(surface: &mut krilla::surface::Surface, fonts: &Fonts, case: &Case, blocks: &[Block]) {
    let mut y = MARGIN;
    for block in blocks {
        match block {
            Block::Title { ar, fr } => {
                if let Some(ar) = ar {
                    draw_line(surface, &fonts.arabic_bold, ar, 15.0, MARGIN, y);
                    y += line_advance(15.0);
                }
                if let Some(fr) = fr {
                    draw_line(surface, &fonts.latin_bold, fr, 15.0, MARGIN, y);
                    y += line_advance(15.0);
                }
                y += 3.0;
            }
            Block::Line { text, rtl, bold, size } => {
                let size = size.unwrap_or(9.0);
                let use_arabic = *rtl || contains_arabic(text);
                let font = match (use_arabic, bold) {
                    (true, true) => &fonts.arabic_bold,
                    (true, false) => &fonts.arabic,
                    (false, true) => &fonts.latin_bold,
                    (false, false) => &fonts.latin,
                };
                draw_line(surface, font, text, size, MARGIN, y);
                y += line_advance(size) + 1.0;
            }
            Block::Bilingual { ar, fr } => {
                draw_line(surface, &fonts.arabic, ar, 9.0, MARGIN, y);
                y += line_advance(9.0);
                draw_line(surface, &fonts.latin, fr, 9.0, MARGIN, y);
                y += line_advance(9.0) + 2.0;
            }
            Block::Table { rtl, headers, rows, .. } => {
                draw_table(surface, fonts, headers, rows, *rtl, &mut y);
            }
            Block::Spacer(h) => y += *h,
        }
    }
    let _ = case;
}

fn main() {
    let fonts = Fonts {
        latin: load_font("IBMPlexSans-Regular.ttf"),
        latin_bold: load_font("IBMPlexSans-Bold.ttf"),
        arabic: load_font("IBMPlexSansArabic-Regular.ttf"),
        arabic_bold: load_font("IBMPlexSansArabic-Bold.ttf"),
    };
    for case in load_cases() {
        let mut document = Document::new();
        let mut page = document.start_page_with(PageSettings::from_wh(PAGE_W, PAGE_H).expect("page size"));
        {
            let mut surface = page.surface();
            surface.set_fill(Some(Fill {
                paint: rgb::Color::new(0, 0, 0).into(),
                opacity: NormalizedF32::ONE,
                rule: Default::default(),
            }));
            draw_blocks(&mut surface, &fonts, &case, &case.blocks);
        }
        page.finish();
        match document.finish() {
            Ok(bytes) => {
                let path = write_pdf("krilla", &case.id, &bytes);
                println!("[krilla] {} -> {} ({} bytes)", case.id, path.display(), bytes.len());
            }
            Err(e) => eprintln!("[krilla] {} FAILED: {e}", case.id),
        }
    }
}
