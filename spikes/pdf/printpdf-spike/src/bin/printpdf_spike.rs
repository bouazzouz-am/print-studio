use pdf_spike::{Block, Case, Cell, contains_arabic, load_cases, paginate, read_font, write_pdf};
use printpdf::*;

const PAGE_W: f32 = 210.0;
const PAGE_H: f32 = 297.0;
const MARGIN: f32 = 14.0;
const CONTENT_W: f32 = PAGE_W - 2.0 * MARGIN;
const LATIN: usize = 0;
const LATIN_BOLD: usize = 1;
const ARABIC: usize = 2;
const ARABIC_BOLD: usize = 3;

struct FontEntry {
    id: FontId,
    font: ParsedFont,
    shaper: LineShaper,
}

fn pt_to_mm(pt: f32) -> f32 {
    pt * 25.4 / 72.0
}

fn line_advance(size_pt: f32) -> f32 {
    pt_to_mm(size_pt) * 1.25 + 0.5
}

fn baseline_offset(size_pt: f32) -> f32 {
    pt_to_mm(size_pt) * 0.95
}

#[allow(clippy::too_many_arguments)]
fn draw_line(
    ops: &mut Vec<Op>,
    fonts: &[FontEntry],
    font_idx: usize,
    text: &str,
    size_pt: f32,
    y_top_mm: f32,
    x_left_mm: f32,
    x_right_mm: f32,
    align_right: bool,
) -> Result<(), String> {
    let entry = &fonts[font_idx];
    let size = Pt(size_pt);
    let line = entry
        .shaper
        .shape(text, size)
        .map_err(|e| format!("shape failed for {text:?}: {e}"))?;
    if line.glyphs.is_empty() {
        return Ok(());
    }
    let width_mm = pt_to_mm(line.width.0);
    let x_mm = if align_right {
        x_right_mm - width_mm
    } else {
        x_left_mm
    };
    let baseline_mm = PAGE_H - (y_top_mm + baseline_offset(size_pt));
    let one = [(entry.id.clone(), entry.font.as_azul())];
    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextMatrix {
        matrix: TextMatrix::Translate(Pt::from(Mm(x_mm)), Pt::from(Mm(baseline_mm))),
    });
    ops.extend(show_placed_glyphs(&one, size, &line.glyphs, Some(text)));
    ops.push(Op::EndTextSection);
    Ok(())
}

fn draw_line_block(
    ops: &mut Vec<Op>,
    fonts: &[FontEntry],
    text: &str,
    rtl: bool,
    bold: bool,
    size: Option<f32>,
    y: &mut f32,
) -> Result<(), String> {
    let size_pt = size.unwrap_or(9.0);
    let use_arabic = rtl || contains_arabic(text);
    let font_idx = match (use_arabic, bold) {
        (true, true) => ARABIC_BOLD,
        (true, false) => ARABIC,
        (false, true) => LATIN_BOLD,
        (false, false) => LATIN,
    };
    draw_line(
        ops,
        fonts,
        font_idx,
        text,
        size_pt,
        *y,
        MARGIN,
        MARGIN + CONTENT_W,
        rtl,
    )?;
    *y += line_advance(size_pt) + 0.6;
    Ok(())
}

fn draw_bilingual(
    ops: &mut Vec<Op>,
    fonts: &[FontEntry],
    ar: &str,
    fr: &str,
    doc_rtl: bool,
    y: &mut f32,
) -> Result<(), String> {
    draw_line(
        ops,
        fonts,
        ARABIC,
        ar,
        9.0,
        *y,
        MARGIN,
        MARGIN + CONTENT_W,
        doc_rtl,
    )?;
    *y += line_advance(9.0);
    draw_line(
        ops,
        fonts,
        LATIN,
        fr,
        9.0,
        *y,
        MARGIN,
        MARGIN + CONTENT_W,
        doc_rtl,
    )?;
    *y += line_advance(9.0) + 0.6;
    Ok(())
}

fn cell_line_count(cell: &Cell) -> usize {
    if cell.single.is_some() {
        1
    } else {
        (cell.ar.is_some() as usize + cell.fr.is_some() as usize).max(1)
    }
}

fn row_height_mm(cells: &[Cell]) -> f32 {
    let lines = cells.iter().map(cell_line_count).max().unwrap_or(1) as f32;
    lines * 3.5 + 1.8
}

#[allow(clippy::too_many_arguments)]
fn draw_cell(
    ops: &mut Vec<Op>,
    fonts: &[FontEntry],
    cell: &Cell,
    x_mm: f32,
    row_top_mm: f32,
    w_mm: f32,
    end_col: bool,
    rtl: bool,
    bold: bool,
) -> Result<(), String> {
    let size_pt = 7.5;
    let x_left = x_mm + 1.2;
    let x_right = x_mm + w_mm - 1.2;
    let mut line_idx = 0usize;
    let mut emit = |text: &str, font_idx: usize, align_right: bool, line_idx: usize| -> Result<(), String> {
        let y_top = row_top_mm + 1.4 + line_idx as f32 * 3.5;
        draw_line(ops, fonts, font_idx, text, size_pt, y_top, x_left, x_right, align_right)
    };
    if let Some(single) = &cell.single {
        let font_idx = if bold { LATIN_BOLD } else { LATIN };
        let align_right = if end_col { !rtl } else { rtl };
        emit(single, font_idx, align_right, line_idx)?;
        line_idx += 1;
    } else {
        if let Some(ar) = &cell.ar {
            let font_idx = if bold { ARABIC_BOLD } else { ARABIC };
            let align_right = if end_col { !rtl } else { rtl };
            emit(ar, font_idx, align_right, line_idx)?;
            line_idx += 1;
        }
        if let Some(fr) = &cell.fr {
            let font_idx = if bold { LATIN_BOLD } else { LATIN };
            let align_right = if end_col { !rtl } else { rtl };
            emit(fr, font_idx, align_right, line_idx)?;
            line_idx += 1;
        }
    }
    let _ = line_idx;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn draw_table(
    ops: &mut Vec<Op>,
    fonts: &[FontEntry],
    headers: &[Cell],
    rows: &[Vec<Cell>],
    end_cols: &[bool],
    rtl: bool,
    y: &mut f32,
) -> Result<(), String> {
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
    let header_h = row_height_mm(headers);
    for i in 0..n {
        draw_cell(ops, fonts, &headers[i], xs[i], *y, widths[i], end_cols[i], rtl, true)?;
    }
    *y += header_h;
    for row in rows {
        let rh = row_height_mm(row);
        for i in 0..n {
            if let Some(cell) = row.get(i) {
                draw_cell(ops, fonts, cell, xs[i], *y, widths[i], end_cols[i], rtl, false)?;
            }
        }
        *y += rh;
    }
    *y += 2.5;
    Ok(())
}

fn draw_blocks(ops: &mut Vec<Op>, fonts: &[FontEntry], case: &Case, blocks: &[Block]) -> Result<(), String> {
    let mut y = MARGIN;
    for block in blocks {
        match block {
            Block::Title { ar, fr } => {
                if let Some(ar) = ar {
                    draw_line(
                        ops,
                        fonts,
                        ARABIC_BOLD,
                        ar,
                        15.0,
                        y,
                        MARGIN,
                        MARGIN + CONTENT_W,
                        case.rtl,
                    )?;
                    y += line_advance(15.0);
                }
                if let Some(fr) = fr {
                    draw_line(
                        ops,
                        fonts,
                        LATIN_BOLD,
                        fr,
                        15.0,
                        y,
                        MARGIN,
                        MARGIN + CONTENT_W,
                        case.rtl,
                    )?;
                    y += line_advance(15.0);
                }
                y += 1.2;
            }
            Block::Line { text, rtl, bold, size } => {
                draw_line_block(ops, fonts, text, *rtl, *bold, *size, &mut y)?;
            }
            Block::Bilingual { ar, fr } => {
                draw_bilingual(ops, fonts, ar, fr, case.rtl, &mut y)?;
            }
            Block::Table { rtl, headers, rows, end_cols } => {
                draw_table(ops, fonts, headers, rows, end_cols, *rtl, &mut y)?;
            }
            Block::Spacer(h) => y += *h,
        }
    }
    Ok(())
}

fn main() {
    let font_names = [
        "IBMPlexSans-Regular.ttf",
        "IBMPlexSans-Bold.ttf",
        "IBMPlexSansArabic-Regular.ttf",
        "IBMPlexSansArabic-Bold.ttf",
    ];
    let mut parsed = Vec::new();
    for name in font_names {
        let data = read_font(name);
        match ParsedFont::from_bytes(&data, 0, &mut Vec::new()) {
            Some(f) => parsed.push(f),
            None => {
                eprintln!("[printpdf] failed to parse {name}");
                std::process::exit(1);
            }
        }
    }
    for case in load_cases() {
        let mut doc = PdfDocument::new(&format!("pdf-spike printpdf {}", case.id));
        let mut fonts: Vec<FontEntry> = parsed
            .iter()
            .map(|font| {
                let id = doc.add_font(font);
                FontEntry {
                    id,
                    font: font.clone(),
                    shaper: LineShaper::new(font),
                }
            })
            .collect();
        let pages_blocks = paginate(
            &case.blocks,
            PAGE_H * 72.0 / 25.4,
            MARGIN * 72.0 / 25.4,
            MARGIN * 72.0 / 25.4,
            CONTENT_W * 72.0 / 25.4,
        );
        let mut pages = Vec::new();
        let mut failed: Option<String> = None;
        for blocks in &pages_blocks {
            let mut ops = Vec::new();
            if let Err(e) = draw_blocks(&mut ops, &fonts, &case, blocks) {
                failed = Some(e);
                break;
            }
            pages.push(PdfPage::new(Mm(PAGE_W), Mm(PAGE_H), ops));
        }
        if let Some(e) = failed {
            eprintln!("[printpdf] {} FAILED: {e}", case.id);
            continue;
        }
        let mut warnings = Vec::new();
        let bytes = doc
            .with_pages(pages)
            .save(&PdfSaveOptions::default(), &mut warnings);
        let path = write_pdf("printpdf", &case.id, &bytes);
        println!(
            "[printpdf] {} -> {} ({} bytes, {} page(s), {} warning(s))",
            case.id,
            path.display(),
            bytes.len(),
            pages_blocks.len(),
            warnings.len()
        );
        for w in warnings.iter().take(5) {
            eprintln!("[printpdf] warning: {}", w.msg);
        }
        let _ = &mut fonts;
    }
}
