use pdf_spike::{Block, Case, Cell, load_cases, read_font, write_pdf};
use std::fs;
use std::path::PathBuf;
use typst::diag::{FileError, FileResult, SourceResult, Warned};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, Source};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Features, Library, LibraryExt, World};
use typst_layout::PagedDocument;

struct TypstWorld {
    main: Source,
    fonts: Vec<Font>,
    book: LazyHash<FontBook>,
    library: LazyHash<Library>,
}

impl TypstWorld {
    fn new(markup: String) -> Self {
        let mut fonts = Vec::new();
        for name in [
            "IBMPlexSans-Regular.ttf",
            "IBMPlexSans-Bold.ttf",
            "IBMPlexSansArabic-Regular.ttf",
            "IBMPlexSansArabic-Bold.ttf",
        ] {
            let data = Bytes::new(read_font(name));
            fonts.extend(Font::iter(data));
        }
        let book = LazyHash::new(FontBook::from_fonts(&fonts));
        let library = LazyHash::new(
            Library::builder()
                .with_features(Features::all())
                .build(),
        );
        Self {
            main: Source::detached(markup),
            fonts,
            book,
            library,
        }
    }
}

impl World for TypstWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::NotFound(PathBuf::from("<not-a-file>")))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main.id() {
            Ok(Bytes::from_string(self.main.clone()))
        } else {
            Err(FileError::NotFound(PathBuf::from("<not-a-file>")))
        }
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        Datetime::from_ymd_hms(2026, 12, 22, 0, 0, 0)
    }
}

fn tstr(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("#(\"{escaped}\")")
}

fn text_expr(text: &str, rtl: bool, size: f32, bold: bool) -> String {
    let fonts = if rtl {
        "(\"IBM Plex Sans Arabic\", \"IBM Plex Sans\")"
    } else {
        "(\"IBM Plex Sans\", \"IBM Plex Sans Arabic\")"
    };
    let lang = if rtl { "ar" } else { "fr" };
    let dir = if rtl { "rtl" } else { "ltr" };
    let weight = if bold { "bold" } else { "regular" };
    format!(
        "#text(font: {fonts}, size: {size}pt, weight: \"{weight}\", lang: \"{lang}\", dir: {dir})[{}]",
        tstr(text)
    )
}

fn aligned(align: &str, content: &str) -> String {
    format!("#align({align})[{content}]")
}

fn render_line(out: &mut String, text: &str, rtl: bool, bold: bool, size: Option<f32>) {
    let size = size.unwrap_or(9.0);
    let align = if rtl { "right" } else { "left" };
    out.push_str(&aligned(align, &text_expr(text, rtl, size, bold)));
    out.push_str("\n\n");
}

fn cell_content(cell: &Cell, bold: bool) -> String {
    if let Some(single) = &cell.single {
        return text_expr(single, false, 8.5, bold);
    }
    let mut parts = Vec::new();
    if let Some(ar) = &cell.ar {
        parts.push(text_expr(ar, true, 8.5, bold));
    }
    if let Some(fr) = &cell.fr {
        parts.push(text_expr(fr, false, 8.5, bold));
    }
    parts.join(" \\ ")
}

fn cell_align(rtl: bool, end_col: bool) -> &'static str {
    match (rtl, end_col) {
        (false, false) => "left",
        (false, true) => "right",
        (true, false) => "right",
        (true, true) => "left",
    }
}

fn render_table(out: &mut String, rtl: bool, headers: &[Cell], rows: &[Vec<Cell>], end_cols: &[bool]) {
    let widths = ["1fr", "3.4em", "4.4em", "5.4em", "5.4em"];
    let order: Vec<usize> = if rtl {
        (0..headers.len()).rev().collect()
    } else {
        (0..headers.len()).collect()
    };
    let visual_widths: Vec<&str> = order.iter().map(|&i| widths[i]).collect();
    out.push_str("#table(\n");
    out.push_str(&format!("  columns: ({}),\n", visual_widths.join(", ")));
    out.push_str("  stroke: 0.4pt + rgb(\"#9aa3ad\"),\n");
    out.push_str("  inset: 4pt,\n");
    out.push_str("  table.header(");
    let header_cells: Vec<String> = order
        .iter()
        .map(|&i| {
            let align = cell_align(rtl, end_cols[i]);
            let content = aligned(align, &cell_content(&headers[i], true));
            format!("[{content}]")
        })
        .collect();
    out.push_str(&header_cells.join(", "));
    out.push_str("),\n");
    for row in rows {
        let cells: Vec<String> = order
            .iter()
            .map(|&i| {
                let align = cell_align(rtl, end_cols[i]);
                let content = aligned(align, &cell_content(&row[i], false));
                format!("[{content}]")
            })
            .collect();
        out.push_str(&format!("  {},\n", cells.join(", ")));
    }
    out.push_str(")\n\n");
}

fn render_case(case: &Case) -> String {
    let mut out = String::new();
    out.push_str("#set page(paper: \"a4\", margin: 14mm)\n");
    out.push_str("#set text(font: (\"IBM Plex Sans\", \"IBM Plex Sans Arabic\"), size: 9pt, lang: \"fr\")\n");
    out.push_str("#set par(leading: 0.55em, spacing: 0.6em)\n");
    out.push_str(&format!("#set document(title: \"{}\")\n\n", case.id));
    for block in &case.blocks {
        match block {
            Block::Title { ar, fr } => {
                let align = if case.rtl { "right" } else { "left" };
                if let Some(ar) = ar {
                    out.push_str(&aligned(align, &text_expr(ar, true, 16.0, true)));
                    out.push_str("\n\n");
                }
                if let Some(fr) = fr {
                    out.push_str(&aligned(align, &text_expr(fr, false, 16.0, true)));
                    out.push_str("\n\n");
                }
            }
            Block::Line {
                text,
                rtl,
                bold,
                size,
            } => render_line(&mut out, text, *rtl, *bold, *size),
            Block::Bilingual { ar, fr } => {
                let align = if case.rtl { "right" } else { "left" };
                out.push_str(&aligned(align, &text_expr(ar, true, 9.0, false)));
                out.push_str("\n\n");
                out.push_str(&aligned(align, &text_expr(fr, false, 9.0, false)));
                out.push_str("\n\n");
            }
            Block::Table {
                rtl,
                headers,
                rows,
                end_cols,
            } => render_table(&mut out, *rtl, headers, rows, end_cols),
            Block::Spacer(_) => out.push_str("#v(2pt)\n\n"),
        }
    }
    out
}

fn main() {
    let out = pdf_spike::out_dir("typst");
    for case in load_cases() {
        let markup = render_case(&case);
        let src_path = out.join(format!("{}.typ", case.id));
        fs::write(&src_path, &markup).expect("write typ source");
        let world = TypstWorld::new(markup);
        let Warned { output, warnings } = typst::compile::<PagedDocument>(&world);
        for w in &warnings {
            eprintln!("[typst] warning {}: {:?}", case.id, w.message);
        }
        let result: SourceResult<Vec<u8>> = output.and_then(|document| {
            let options = typst_pdf::PdfOptions::default();
            typst_pdf::pdf(&document, &options)
        });
        match result {
            Ok(bytes) => {
                let path = write_pdf("typst", &case.id, &bytes);
                println!("[typst] {} -> {} ({} bytes)", case.id, path.display(), bytes.len());
            }
            Err(errors) => {
                eprintln!("[typst] {} FAILED:", case.id);
                for e in errors {
                    eprintln!("  {}: {:?}", e.message, e.span);
                }
            }
        }
    }
}
