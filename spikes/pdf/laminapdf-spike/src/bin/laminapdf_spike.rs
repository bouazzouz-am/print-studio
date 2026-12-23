use laminapdf::{
    Alignment, BuildOptions, Builder, Color, Direction, FontHandle, Overflow, PageSize, PointPt, Pt,
    RectPt, SaveOptions, StrokeStyle, Surface, TextBoxOptions,
};
use pdf_spike::{Block, Case, Cell, contains_arabic, load_cases, paginate, read_font, write_pdf};

const PAGE_W: f64 = 595.276;
const PAGE_H: f64 = 841.89;
const MARGIN: f64 = 40.0;
const CONTENT_W: f64 = PAGE_W - 2.0 * MARGIN;

struct Fonts {
    latin: FontHandle,
    latin_bold: FontHandle,
    arabic: FontHandle,
    arabic_bold: FontHandle,
}

fn tbox(
    s: &mut Surface,
    text: &str,
    font: &FontHandle,
    size: f64,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    dir: Direction,
    align: Alignment,
) -> Result<Option<f64>, String> {
    let opts = TextBoxOptions::new()
        .with_direction(dir)
        .with_align(align)
        .with_line_height(1.18)
        .with_overflow(Overflow::Clip);
    let rect = RectPt::from_points(x, y, w, h);
    let layout = s
        .text_box(text, font, Pt::new(size), rect, &opts)
        .map_err(|e| e.to_string())?;
    Ok(layout.bottom().map(|p| p.get()))
}

fn line_box(
    s: &mut Surface,
    text: &str,
    font: &FontHandle,
    size: f64,
    x: f64,
    y: f64,
    w: f64,
    dir: Direction,
    align: Alignment,
) -> Result<f64, String> {
    let h = (size * 4.0).max(28.0);
    let bottom = tbox(s, text, font, size, x, y, w, h, dir, align)?;
    Ok(bottom.unwrap_or(y + size * 1.45) + 3.0)
}

fn draw_line(s: &mut Surface, fonts: &Fonts, text: &str, rtl: bool, bold: bool, size: Option<f32>, y: f64) -> Result<f64, String> {
    let size = size.unwrap_or(9.0) as f64;
    // IBM Plex Sans Arabic covers both scripts, so use it whenever the line
    // contains Arabic (including LTR-context mixed lines).
    let use_arabic = rtl || contains_arabic(text);
    let (font, dir, align) = if use_arabic {
        (
            if bold { &fonts.arabic_bold } else { &fonts.arabic },
            if rtl { Direction::RightToLeft } else { Direction::LeftToRight },
            if rtl { Alignment::Right } else { Alignment::Left },
        )
    } else {
        (
            if bold { &fonts.latin_bold } else { &fonts.latin },
            Direction::LeftToRight,
            Alignment::Left,
        )
    };
    line_box(s, text, font, size, MARGIN, y, CONTENT_W, dir, align)
}

fn draw_bilingual(s: &mut Surface, fonts: &Fonts, ar: &str, fr: &str, doc_rtl: bool, y: f64) -> Result<f64, String> {
    let align = if doc_rtl { Alignment::Right } else { Alignment::Left };
    let y = line_box(s, ar, &fonts.arabic, 9.0, MARGIN, y, CONTENT_W, Direction::RightToLeft, align)?;
    line_box(s, fr, &fonts.latin, 9.0, MARGIN, y, CONTENT_W, Direction::LeftToRight, align)
}

fn cell_lines(cell: &Cell) -> usize {
    if cell.single.is_some() {
        1
    } else {
        (cell.ar.is_some() as usize + cell.fr.is_some() as usize).max(1)
    }
}

fn row_height(cells: &[Cell]) -> f64 {
    let lines = cells.iter().map(cell_lines).max().unwrap_or(1) as f64;
    lines * 10.0 + 8.0
}

fn draw_cell_text(
    s: &mut Surface,
    text: &str,
    font: &FontHandle,
    size: f64,
    x: f64,
    y: f64,
    w: f64,
    dir: Direction,
    align: Alignment,
) -> Result<(), String> {
    let bottom = tbox(s, text, font, size, x, y, w, 26.0, dir, align)?;
    let _ = bottom;
    Ok(())
}

fn draw_cell(
    s: &mut Surface,
    fonts: &Fonts,
    cell: &Cell,
    x: f64,
    y: f64,
    w: f64,
    end_col: bool,
    rtl: bool,
    bold: bool,
) -> Result<(), String> {
    let inner_x = x + 2.0;
    let inner_w = (w - 4.0).max(4.0);
    let size = 8.5;
    // Mirrored alignment: in an RTL table the numeric "end" columns sit on the
    // visual left, so they align left; description columns align right.
    let align = if end_col == rtl { Alignment::Left } else { Alignment::Right };
    let mut line_idx = 0usize;
    if let Some(single) = &cell.single {
        let font = if bold { &fonts.latin_bold } else { &fonts.latin };
        // Numbers are always laid out with LTR base direction so token groups
        // ("5 100 DA") are never reordered by the RTL table context.
        draw_cell_text(s, single, font, size, inner_x, y + 3.0 + 10.0 * line_idx as f64, inner_w, Direction::LeftToRight, align)?;
        line_idx += 1;
    } else {
        if let Some(ar) = &cell.ar {
            draw_cell_text(
                s,
                ar,
                if bold { &fonts.arabic_bold } else { &fonts.arabic },
                size,
                inner_x,
                y + 3.0 + 10.0 * line_idx as f64,
                inner_w,
                Direction::RightToLeft,
                align,
            )?;
            line_idx += 1;
        }
        if let Some(fr) = &cell.fr {
            draw_cell_text(
                s,
                fr,
                if bold { &fonts.latin_bold } else { &fonts.latin },
                size,
                inner_x,
                y + 3.0 + 10.0 * line_idx as f64,
                inner_w,
                Direction::LeftToRight,
                align,
            )?;
            line_idx += 1;
        }
    }
    let _ = line_idx;
    Ok(())
}

fn hrule(s: &mut Surface, y: f64) -> Result<(), String> {
    s.stroke_color(Color::rgb8(0x9a, 0xa3, 0xad));
    let style = StrokeStyle {
        width: Pt::new(0.5),
        ..StrokeStyle::default()
    };
    s.path(|p| {
        p.move_to(PointPt::from_points(MARGIN, y));
        p.line_to(PointPt::from_points(MARGIN + CONTENT_W, y));
    })
    .stroke(&style);
    Ok(())
}

fn draw_table(
    s: &mut Surface,
    fonts: &Fonts,
    headers: &[Cell],
    rows: &[Vec<Cell>],
    end_cols: &[bool],
    rtl: bool,
    y_start: f64,
) -> Result<f64, String> {
    let n = headers.len();
    let fractions = [0.58, 0.08, 0.10, 0.12, 0.12];
    let widths: Vec<f64> = (0..n).map(|i| CONTENT_W * fractions.get(i).copied().unwrap_or(0.1)).collect();
    let mut xs = vec![0.0; n];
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
    let mut y = y_start;
    hrule(s, y)?;
    let header_h = row_height(headers);
    for i in 0..n {
        draw_cell(s, fonts, &headers[i], xs[i], y, widths[i], end_cols[i], rtl, true)?;
    }
    y += header_h;
    hrule(s, y)?;
    for row in rows {
        let rh = row_height(row);
        for i in 0..n {
            if let Some(cell) = row.get(i) {
                draw_cell(s, fonts, cell, xs[i], y, widths[i], end_cols[i], rtl, false)?;
            }
        }
        y += rh;
        hrule(s, y)?;
    }
    Ok(y + 6.0)
}

fn draw_page(s: &mut Surface, fonts: &Fonts, case: &Case, blocks: &[Block]) -> Result<(), String> {
    let mut y = MARGIN;
    for block in blocks {
        y = match block {
            Block::Title { ar, fr } => {
                let align_ar = if case.rtl { Alignment::Right } else { Alignment::Left };
                let align_fr = if case.rtl { Alignment::Right } else { Alignment::Left };
                let mut y = y;
                if let Some(ar) = ar {
                    y = line_box(
                        s,
                        ar,
                        &fonts.arabic_bold,
                        16.0,
                        MARGIN,
                        y,
                        CONTENT_W,
                        Direction::RightToLeft,
                        align_ar,
                    )?;
                }
                if let Some(fr) = fr {
                    y = line_box(
                        s,
                        fr,
                        &fonts.latin_bold,
                        16.0,
                        MARGIN,
                        y,
                        CONTENT_W,
                        Direction::LeftToRight,
                        align_fr,
                    )?;
                }
                y + 2.0
            }
            Block::Line { text, rtl, bold, size } => draw_line(s, fonts, text, *rtl, *bold, *size, y)?,
            Block::Bilingual { ar, fr } => draw_bilingual(s, fonts, ar, fr, case.rtl, y)?,
            Block::Table { rtl, headers, rows, end_cols } => {
                draw_table(s, fonts, headers, rows, end_cols, *rtl, y)?
            }
            Block::Spacer(h) => y + *h as f64,
        };
    }
    let _ = y;
    Ok(())
}

fn main() {
    for case in load_cases() {
        let mut b = Builder::new(BuildOptions::new());
        let fonts = match (|| -> Result<Fonts, String> {
            Ok(Fonts {
                latin: b.font_bytes(read_font("IBMPlexSans-Regular.ttf")).map_err(|e| e.to_string())?,
                latin_bold: b.font_bytes(read_font("IBMPlexSans-Bold.ttf")).map_err(|e| e.to_string())?,
                arabic: b.font_bytes(read_font("IBMPlexSansArabic-Regular.ttf")).map_err(|e| e.to_string())?,
                arabic_bold: b.font_bytes(read_font("IBMPlexSansArabic-Bold.ttf")).map_err(|e| e.to_string())?,
            })
        })() {
            Ok(f) => f,
            Err(e) => {
                eprintln!("[laminapdf] {} font load failed: {e}", case.id);
                continue;
            }
        };
        let pages = paginate(&case.blocks, PAGE_H as f32, MARGIN as f32, MARGIN as f32, CONTENT_W as f32);
        let mut failed: Option<String> = None;
        for blocks in &pages {
            let mut page = b.page(PageSize::A4);
            {
                let s = page.surface();
                if let Err(e) = draw_page(s, &fonts, &case, blocks) {
                    failed = Some(e);
                }
            }
            if let Err(e) = page.finish() {
                failed = Some(e.to_string());
            }
            if failed.is_some() {
                break;
            }
        }
        if let Some(e) = failed {
            eprintln!("[laminapdf] {} FAILED: {e}", case.id);
            continue;
        }
        let mut doc = match b.finish() {
            Ok(d) => d,
            Err(e) => {
                eprintln!("[laminapdf] {} finish FAILED: {e}", case.id);
                continue;
            }
        };
        match doc.save(&SaveOptions::new()) {
            Ok(saved) => {
                let path = write_pdf("laminapdf", &case.id, &saved.bytes);
                println!(
                    "[laminapdf] {} -> {} ({} bytes, {} page(s))",
                    case.id,
                    path.display(),
                    saved.bytes.len(),
                    pages.len()
                );
            }
            Err(e) => eprintln!("[laminapdf] {} save FAILED: {e}", case.id),
        }
    }
}
