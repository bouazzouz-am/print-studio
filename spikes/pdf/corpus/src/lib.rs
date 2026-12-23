//! Throwaway M0-P3.17 harness: renders the fixed PDF corpus through candidate
//! Rust PDF libraries and writes outputs under `spikes/pdf/out/<candidate>/`.
//! Not part of the application workspace and not shipped.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub fn manifest_dir() -> PathBuf {
    // This crate lives in spikes/pdf/corpus; shared assets live in spikes/pdf.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
}

pub fn fonts_dir() -> PathBuf {
    manifest_dir().join("fonts")
}

pub fn fixtures_dir() -> PathBuf {
    manifest_dir()
        .join("..")
        .join("..")
        .join("tests")
        .join("fixtures")
        .join("pdf")
}

pub fn out_dir(candidate: &str) -> PathBuf {
    let dir = manifest_dir().join("out").join(candidate);
    fs::create_dir_all(&dir).expect("create output dir");
    dir
}

#[derive(Debug, Clone)]
pub struct Case {
    pub id: String,
    pub rtl: bool,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone)]
pub enum Block {
    Title {
        ar: Option<String>,
        fr: Option<String>,
    },
    Line {
        text: String,
        rtl: bool,
        bold: bool,
        size: Option<f32>,
    },
    Bilingual {
        ar: String,
        fr: String,
    },
    Table {
        rtl: bool,
        headers: Vec<Cell>,
        rows: Vec<Vec<Cell>>,
        end_cols: Vec<bool>,
    },
    Spacer(f32),
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub ar: Option<String>,
    pub fr: Option<String>,
    pub single: Option<String>,
}

impl Cell {
    pub fn single(text: impl Into<String>) -> Self {
        Self {
            ar: None,
            fr: None,
            single: Some(text.into()),
        }
    }

    pub fn ar(text: impl Into<String>) -> Self {
        Self {
            ar: Some(text.into()),
            fr: None,
            single: None,
        }
    }

    pub fn fr(text: impl Into<String>) -> Self {
        Self {
            ar: None,
            fr: Some(text.into()),
            single: None,
        }
    }

    pub fn both(ar: impl Into<String>, fr: impl Into<String>) -> Self {
        Self {
            ar: Some(ar.into()),
            fr: Some(fr.into()),
            single: None,
        }
    }
}

impl Block {
    pub fn line(text: impl Into<String>, rtl: bool) -> Self {
        Self::Line {
            text: text.into(),
            rtl,
            bold: false,
            size: None,
        }
    }

    pub fn bold_line(text: impl Into<String>, rtl: bool) -> Self {
        Self::Line {
            text: text.into(),
            rtl,
            bold: true,
            size: None,
        }
    }

    pub fn small_line(text: impl Into<String>, rtl: bool, size: f32) -> Self {
        Self::Line {
            text: text.into(),
            rtl,
            bold: false,
            size: Some(size),
        }
    }

    pub fn section(text: impl Into<String>) -> Self {
        Self::Line {
            text: text.into(),
            rtl: false,
            bold: true,
            size: Some(10.5),
        }
    }
}

fn req<'a>(v: &'a Value, pointer: &str) -> &'a str {
    v.pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("missing string at {pointer}"))
}

fn arr<'a>(v: &'a Value, pointer: &str) -> &'a Vec<Value> {
    v.pointer(pointer)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("missing array at {pointer}"))
}

fn load_json(name: &str) -> Value {
    let path = fixtures_dir().join(name);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("parse {path:?}: {e}"))
}

fn fr_table(v: &Value) -> Block {
    let lines = arr(v, "/table/lines");
    let headers = vec![
        Cell::fr(req(v, "/labels_fr/description")),
        Cell::fr(req(v, "/labels_fr/qty")),
        Cell::fr(req(v, "/labels_fr/unit")),
        Cell::fr(req(v, "/labels_fr/unit_price")),
        Cell::fr(req(v, "/labels_fr/line_total")),
    ];
    let rows = lines
        .iter()
        .map(|l| {
            vec![
                Cell::fr(req(l, "/description_fr")),
                Cell::single(req(l, "/qty_display")),
                Cell::fr(req(l, "/unit_fr")),
                Cell::single(req(l, "/unit_price_display")),
                Cell::single(req(l, "/total_display")),
            ]
        })
        .collect();
    Block::Table {
        rtl: false,
        headers,
        rows,
        end_cols: vec![false, true, false, true, true],
    }
}

fn ar_table(v: &Value) -> Block {
    let lines = arr(v, "/table/lines");
    let headers = vec![
        Cell::ar(req(v, "/labels_ar/description")),
        Cell::ar(req(v, "/labels_ar/qty")),
        Cell::ar(req(v, "/labels_ar/unit")),
        Cell::ar(req(v, "/labels_ar/unit_price")),
        Cell::ar(req(v, "/labels_ar/line_total")),
    ];
    let rows = lines
        .iter()
        .map(|l| {
            vec![
                Cell::ar(req(l, "/description_ar")),
                Cell::single(req(l, "/qty_display")),
                Cell::ar(req(l, "/unit_ar")),
                Cell::single(req(l, "/unit_price_display")),
                Cell::single(req(l, "/total_display")),
            ]
        })
        .collect();
    Block::Table {
        rtl: true,
        headers,
        rows,
        end_cols: vec![false, true, false, true, true],
    }
}

fn bilingual_table(v: &Value) -> Block {
    let lines = arr(v, "/table/lines");
    let headers = ["description", "qty", "unit", "unit_price", "line_total"]
        .iter()
        .map(|key| {
            Cell::both(
                req(v, &format!("/labels/{key}/ar")),
                req(v, &format!("/labels/{key}/fr")),
            )
        })
        .collect();
    let rows = lines
        .iter()
        .map(|l| {
            vec![
                Cell::both(req(l, "/description_ar"), req(l, "/description_fr")),
                Cell::single(req(l, "/qty_display")),
                Cell::both(req(l, "/unit_ar"), req(l, "/unit_fr")),
                Cell::single(req(l, "/unit_price_display")),
                Cell::single(req(l, "/total_display")),
            ]
        })
        .collect();
    Block::Table {
        rtl: true,
        headers,
        rows,
        end_cols: vec![false, true, false, true, true],
    }
}

fn fr_devis() -> Case {
    let v = load_json("fr_devis.json");
    let mut blocks = vec![
        Block::Title {
            ar: None,
            fr: Some(req(&v, "/document/title_fr").to_string()),
        },
        Block::bold_line(
            format!("Émetteur : {}", req(&v, "/header/agency/name_fr")),
            false,
        ),
        Block::line(req(&v, "/header/agency/address_fr"), false),
        Block::line(
            format!(
                "Téléphone : {} — {}",
                req(&v, "/header/agency/phone"),
                req(&v, "/header/agency/email")
            ),
            false,
        ),
        Block::line(
            format!(
                "RC : {} — NIF : {} — NIS : {} — AI : {}",
                req(&v, "/header/agency/rc"),
                req(&v, "/header/agency/nif"),
                req(&v, "/header/agency/nis"),
                req(&v, "/header/agency/ai")
            ),
            false,
        ),
        Block::bold_line(
            format!("Client : {}", req(&v, "/client/name_fr")),
            false,
        ),
        Block::line(req(&v, "/client/address_fr"), false),
        Block::line(
            format!(
                "Téléphone : {} — NIF : {}",
                req(&v, "/client/phone"),
                req(&v, "/client/nif")
            ),
            false,
        ),
        Block::bold_line(
            format!(
                "{} N° {} — Date : {} — Révision : {}",
                req(&v, "/document/title_fr"),
                req(&v, "/document/number"),
                req(&v, "/document/date_display"),
                req(&v, "/document/revision")
            ),
            false,
        ),
        Block::line(req(&v, "/document/validity_display_fr"), false),
        fr_table(&v),
        Block::bold_line(
            format!(
                "{} : {}",
                req(&v, "/labels_fr/grand_total"),
                req(&v, "/totals/total_display")
            ),
            false,
        ),
        Block::line(
            format!(
                "{} : {}",
                req(&v, "/labels_fr/amount_in_words"),
                req(&v, "/totals/amount_in_words_fr")
            ),
            false,
        ),
        Block::line(
            format!(
                "{} : {}",
                req(&v, "/labels_fr/payment_terms"),
                req(&v, "/payment_terms_fr")
            ),
            false,
        ),
        Block::line(req(&v, "/labels_fr/signature"), false),
        Block::line(req(&v, "/footer_fr"), false),
    ];
    blocks.push(Block::Spacer(1.0));
    Case {
        id: "fr_devis".into(),
        rtl: false,
        blocks,
    }
}

fn ar_devis() -> Case {
    let v = load_json("ar_devis.json");
    let blocks = vec![
        Block::Title {
            ar: Some(req(&v, "/document/title_ar").to_string()),
            fr: None,
        },
        Block::bold_line(
            format!("المؤسسة: {}", req(&v, "/header/agency/name_ar")),
            true,
        ),
        Block::line(req(&v, "/header/agency/address_ar"), true),
        Block::line(
            format!(
                "الهاتف: {} — البريد الإلكتروني: {}",
                req(&v, "/header/agency/phone"),
                req(&v, "/header/agency/email")
            ),
            true,
        ),
        Block::line(
            format!(
                "الر.ت: {} — الرقم الجبائي: {} — ن.ت: {} — رقم التعريف: {}",
                req(&v, "/header/agency/rc"),
                req(&v, "/header/agency/nif"),
                req(&v, "/header/agency/nis"),
                req(&v, "/header/agency/ai")
            ),
            true,
        ),
        Block::bold_line(
            format!("العميل: {}", req(&v, "/client/name_ar")),
            true,
        ),
        Block::line(req(&v, "/client/address_ar"), true),
        Block::line(
            format!(
                "الهاتف: {} — NIF: {}",
                req(&v, "/client/phone"),
                req(&v, "/client/nif")
            ),
            true,
        ),
        Block::bold_line(
            format!(
                "{} — الرقم: {} — التاريخ: {} — المراجعة: {}",
                req(&v, "/document/title_ar"),
                req(&v, "/document/number"),
                req(&v, "/document/date_display"),
                req(&v, "/document/revision")
            ),
            true,
        ),
        Block::line(req(&v, "/document/validity_display_ar"), true),
        ar_table(&v),
        Block::bold_line(
            format!(
                "{}: {}",
                req(&v, "/labels_ar/grand_total"),
                req(&v, "/totals/total_display")
            ),
            true,
        ),
        Block::line(
            format!(
                "{}: {}",
                req(&v, "/labels_ar/amount_in_words"),
                req(&v, "/totals/amount_in_words_ar")
            ),
            true,
        ),
        Block::line(
            format!(
                "{}: {}",
                req(&v, "/labels_ar/payment_terms"),
                req(&v, "/payment_terms_ar")
            ),
            true,
        ),
        Block::line(req(&v, "/labels_ar/signature"), true),
        Block::line(req(&v, "/footer_ar"), true),
    ];
    Case {
        id: "ar_devis".into(),
        rtl: true,
        blocks,
    }
}

fn bilingual_devis() -> Case {
    let v = load_json("bilingual_devis.json");
    let blocks = vec![
        Block::Title {
            ar: Some(req(&v, "/document/title_ar").to_string()),
            fr: Some(req(&v, "/document/title_fr").to_string()),
        },
        Block::Bilingual {
            ar: req(&v, "/header/agency/name_ar").into(),
            fr: req(&v, "/header/agency/name_fr").into(),
        },
        Block::Bilingual {
            ar: req(&v, "/header/agency/address_ar").into(),
            fr: req(&v, "/header/agency/address_fr").into(),
        },
        Block::Bilingual {
            ar: format!(
                "الهاتف: {} — {}",
                req(&v, "/header/agency/phone"),
                req(&v, "/header/agency/email")
            ),
            fr: format!(
                "Téléphone : {} — {}",
                req(&v, "/header/agency/phone"),
                req(&v, "/header/agency/email")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "الر.ت: {} — الرقم الجبائي: {} — ن.ت: {} — رقم التعريف: {}",
                req(&v, "/header/agency/rc"),
                req(&v, "/header/agency/nif"),
                req(&v, "/header/agency/nis"),
                req(&v, "/header/agency/ai")
            ),
            fr: format!(
                "RC : {} — NIF : {} — NIS : {} — AI : {}",
                req(&v, "/header/agency/rc"),
                req(&v, "/header/agency/nif"),
                req(&v, "/header/agency/nis"),
                req(&v, "/header/agency/ai")
            ),
        },
        Block::Bilingual {
            ar: format!("العميل: {}", req(&v, "/client/name_ar")),
            fr: format!("Client : {}", req(&v, "/client/name_fr")),
        },
        Block::Bilingual {
            ar: req(&v, "/client/address_ar").into(),
            fr: req(&v, "/client/address_fr").into(),
        },
        Block::Bilingual {
            ar: format!(
                "الهاتف: {} — {} — NIF: {} — الر.ت: {}",
                req(&v, "/client/phone"),
                req(&v, "/client/email"),
                req(&v, "/client/nif"),
                req(&v, "/client/rc")
            ),
            fr: format!(
                "Téléphone : {} — {} — NIF : {} — RC : {}",
                req(&v, "/client/phone"),
                req(&v, "/client/email"),
                req(&v, "/client/nif"),
                req(&v, "/client/rc")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "الرقم: {} — التاريخ: {} — المراجعة: {}",
                req(&v, "/document/number"),
                req(&v, "/document/date_display"),
                req(&v, "/document/revision")
            ),
            fr: format!(
                "N° : {} — Date : {} — Révision : {}",
                req(&v, "/document/number"),
                req(&v, "/document/date_display"),
                req(&v, "/document/revision")
            ),
        },
        Block::Bilingual {
            ar: req(&v, "/document/validity_display_ar").into(),
            fr: req(&v, "/document/validity_display_fr").into(),
        },
        bilingual_table(&v),
        Block::Bilingual {
            ar: format!(
                "{}: {}",
                req(&v, "/labels/grand_total/ar"),
                req(&v, "/totals/total_display")
            ),
            fr: format!(
                "{} : {}",
                req(&v, "/labels/grand_total/fr"),
                req(&v, "/totals/total_display")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "{}: {}",
                req(&v, "/labels/amount_in_words/ar"),
                req(&v, "/totals/amount_in_words_ar")
            ),
            fr: format!(
                "{} : {}",
                req(&v, "/labels/amount_in_words/fr"),
                req(&v, "/totals/amount_in_words_fr")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "{}: {}",
                req(&v, "/labels/payment_terms/ar"),
                req(&v, "/payment_terms_ar")
            ),
            fr: format!(
                "{} : {}",
                req(&v, "/labels/payment_terms/fr"),
                req(&v, "/payment_terms_fr")
            ),
        },
        Block::Bilingual {
            ar: req(&v, "/labels/signature/ar").into(),
            fr: req(&v, "/labels/signature/fr").into(),
        },
        Block::Bilingual {
            ar: req(&v, "/footer_ar").into(),
            fr: req(&v, "/footer_fr").into(),
        },
    ];
    Case {
        id: "bilingual_devis".into(),
        rtl: true,
        blocks,
    }
}

fn bilingual_bl() -> Case {
    let v = load_json("bilingual_bl.json");
    let blocks = vec![
        Block::Title {
            ar: Some(req(&v, "/document/title_ar").to_string()),
            fr: Some(req(&v, "/document/title_fr").to_string()),
        },
        Block::Bilingual {
            ar: req(&v, "/header/agency/name_ar").into(),
            fr: req(&v, "/header/agency/name_fr").into(),
        },
        Block::Bilingual {
            ar: req(&v, "/header/agency/address_ar").into(),
            fr: req(&v, "/header/agency/address_fr").into(),
        },
        Block::Bilingual {
            ar: format!(
                "الهاتف: {} — {}",
                req(&v, "/header/agency/phone"),
                req(&v, "/header/agency/email")
            ),
            fr: format!(
                "Téléphone : {} — {}",
                req(&v, "/header/agency/phone"),
                req(&v, "/header/agency/email")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "الر.ت: {} — الرقم الجبائي: {} — ن.ت: {} — رقم التعريف: {}",
                req(&v, "/header/agency/rc"),
                req(&v, "/header/agency/nif"),
                req(&v, "/header/agency/nis"),
                req(&v, "/header/agency/ai")
            ),
            fr: format!(
                "RC : {} — NIF : {} — NIS : {} — AI : {}",
                req(&v, "/header/agency/rc"),
                req(&v, "/header/agency/nif"),
                req(&v, "/header/agency/nis"),
                req(&v, "/header/agency/ai")
            ),
        },
        Block::Bilingual {
            ar: format!("العميل: {}", req(&v, "/client/name_ar")),
            fr: format!("Client : {}", req(&v, "/client/name_fr")),
        },
        Block::Bilingual {
            ar: req(&v, "/client/address_ar").into(),
            fr: req(&v, "/client/address_fr").into(),
        },
        Block::Bilingual {
            ar: format!(
                "الهاتف: {} — NIF: {}",
                req(&v, "/client/phone"),
                req(&v, "/client/nif")
            ),
            fr: format!(
                "Téléphone : {} — NIF : {}",
                req(&v, "/client/phone"),
                req(&v, "/client/nif")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "الرقم: {} — التاريخ: {} — المرجع: {} {}",
                req(&v, "/document/number"),
                req(&v, "/document/date_display"),
                req(&v, "/document/reference_devis"),
                req(&v, "/document/reference_revision")
            ),
            fr: format!(
                "N° : {} — Date : {} — Référence : {} {}",
                req(&v, "/document/number"),
                req(&v, "/document/date_display"),
                req(&v, "/document/reference_devis"),
                req(&v, "/document/reference_revision")
            ),
        },
        bilingual_table(&v),
        Block::Bilingual {
            ar: format!(
                "{}: {}",
                req(&v, "/labels/grand_total/ar"),
                req(&v, "/totals/total_display")
            ),
            fr: format!(
                "{} : {}",
                req(&v, "/labels/grand_total/fr"),
                req(&v, "/totals/total_display")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "{}: {}",
                req(&v, "/labels/deposit_received/ar"),
                req(&v, "/totals/deposit_received_display")
            ),
            fr: format!(
                "{} : {}",
                req(&v, "/labels/deposit_received/fr"),
                req(&v, "/totals/deposit_received_display")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "{}: {}",
                req(&v, "/labels/remaining_due/ar"),
                req(&v, "/totals/remaining_due_display")
            ),
            fr: format!(
                "{} : {}",
                req(&v, "/labels/remaining_due/fr"),
                req(&v, "/totals/remaining_due_display")
            ),
        },
        Block::Bilingual {
            ar: format!(
                "{}: {}",
                req(&v, "/labels/payment_terms/ar"),
                req(&v, "/payment_terms_ar")
            ),
            fr: format!(
                "{} : {}",
                req(&v, "/labels/payment_terms/fr"),
                req(&v, "/payment_terms_fr")
            ),
        },
        Block::Bilingual {
            ar: req(&v, "/labels/signature/ar").into(),
            fr: req(&v, "/labels/signature/fr").into(),
        },
        Block::Bilingual {
            ar: req(&v, "/footer_ar").into(),
            fr: req(&v, "/footer_fr").into(),
        },
    ];
    Case {
        id: "bilingual_bl".into(),
        rtl: true,
        blocks,
    }
}

fn bidi_stress() -> Case {
    let v = load_json("bidi_stress.json");
    let probes = arr(&v, "/probes");
    let mut blocks = vec![Block::Title {
        ar: None,
        fr: Some("Bidi stress probes (18)".into()),
    }];
    for (i, p) in probes.iter().enumerate() {
        let id = req(p, "/id");
        let context = req(p, "/context");
        let text = req(p, "/text");
        blocks.push(Block::small_line(
            format!("{}. {id}", i + 1),
            false,
            7.5,
        ));
        blocks.push(Block::small_line(text, context == "rtl", 9.0));
    }
    Case {
        id: "bidi_stress".into(),
        rtl: true,
        blocks,
    }
}

fn numeric_formats() -> Case {
    let v = load_json("numeric_formats.json");
    let mut blocks = vec![
        Block::Title {
            ar: None,
            fr: Some("Numeric formats".into()),
        },
        Block::section("Money (9)"),
    ];
    for item in arr(&v, "/money") {
        blocks.push(Block::small_line(req(item, "/display"), false, 9.0));
    }
    blocks.push(Block::section("Dates (4)"));
    for item in arr(&v, "/dates") {
        blocks.push(Block::small_line(req(item, "/display"), false, 9.0));
    }
    blocks.push(Block::section("Quantities (7)"));
    for item in arr(&v, "/quantities") {
        blocks.push(Block::small_line(req(item, "/display"), false, 9.0));
    }
    blocks.push(Block::section("Percentages (5)"));
    for item in arr(&v, "/percentages") {
        blocks.push(Block::small_line(req(item, "/display"), false, 9.0));
    }
    blocks.push(Block::section("Amounts in words (FR)"));
    for item in arr(&v, "/amount_in_words") {
        blocks.push(Block::small_line(req(item, "/fr"), false, 9.0));
    }
    blocks.push(Block::section("Amounts in words (AR)"));
    for item in arr(&v, "/amount_in_words") {
        blocks.push(Block::small_line(req(item, "/ar"), true, 9.0));
    }
    blocks.push(Block::section("RTL lines with numbers"));
    for item in arr(&v, "/rtl_lines_with_numbers") {
        blocks.push(Block::small_line(req(item, "/text"), true, 9.0));
    }
    Case {
        id: "numeric_formats".into(),
        rtl: false,
        blocks,
    }
}

pub fn load_cases() -> Vec<Case> {
    let mut cases = vec![
        fr_devis(),
        ar_devis(),
        bilingual_devis(),
        bilingual_bl(),
        bidi_stress(),
        numeric_formats(),
    ];
    for case in &mut cases {
        isolate_case(case);
    }
    cases
}

pub fn case_title(case: &Case) -> &str {
    &case.id
}

/// Estimate a block height in points for simple pagination in manual renderers.
pub fn estimate_block_height(block: &Block, content_width: f32) -> f32 {
    match block {
        Block::Title { ar, fr } => {
            let lines = ar.is_some() as usize + fr.is_some() as usize;
            18.0 + 10.0 * lines.max(1) as f32
        }
        Block::Line { text, size, .. } => {
            let size = size.unwrap_or(9.0);
            let est_width = text.chars().count() as f32 * size * 0.52;
            let lines = (est_width / content_width).ceil().max(1.0);
            lines * size * 1.45 + 3.0
        }
        Block::Bilingual { .. } => 2.0 * 9.0 * 1.45 + 4.0,
        Block::Table { headers, rows, .. } => {
            let header_lines = headers
                .iter()
                .map(|c| if c.single.is_some() { 1 } else { 2 })
                .max()
                .unwrap_or(1) as f32;
            let row_lines: f32 = rows
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|c| if c.single.is_some() { 1 } else { 2 })
                        .max()
                        .unwrap_or(1) as f32
                })
                .sum();
            (header_lines + row_lines) * 11.0 + (rows.len() as f32 + 1.0) * 6.0 + 8.0
        }
        Block::Spacer(h) => *h,
    }
}

pub fn paginate(
    blocks: &[Block],
    page_height: f32,
    margin_top: f32,
    margin_bottom: f32,
    content_width: f32,
) -> Vec<Vec<Block>> {
    let usable = page_height - margin_top - margin_bottom;
    let mut pages: Vec<Vec<Block>> = Vec::new();
    let mut current: Vec<Block> = Vec::new();
    let mut used = 0.0_f32;
    for block in blocks {
        let h = estimate_block_height(block, content_width);
        if !current.is_empty() && used + h > usable {
            pages.push(std::mem::take(&mut current));
            used = 0.0;
        }
        used += h;
        current.push(block.clone());
    }
    if !current.is_empty() {
        pages.push(current);
    }
    if pages.is_empty() {
        pages.push(Vec::new());
    }
    pages
}

/// True when the text contains an Arabic-script character. Used by the manual
/// renderers to pick a font that covers both Arabic and Latin (IBM Plex Sans
/// Arabic covers both) instead of falling back to a Latin-only font.
pub fn contains_arabic(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{FB50}'..='\u{FDFF}'))
}

/// Wrap an LTR run in Unicode isolates (U+2066 LRI ... U+2069 PDI) so it stays
/// one LTR island inside an RTL line. The corpus stores logical text only; the
/// renderer is responsible for isolating values (amounts, dates, codes, phone,
/// email, URL, IDs) as required by AC-14.
pub fn lri(s: &str) -> String {
    format!("\u{2066}{s}\u{2069}")
}

/// Wrap an RTL run (Arabic in an LTR line) in U+2067 RLI ... U+2069 PDI.
pub fn rli(s: &str) -> String {
    format!("\u{2067}{s}\u{2069}")
}

/// Literal LTR values that must stay intact islands inside RTL text (amounts,
/// dates, phone numbers, emails, URLs, fiscal IDs, dimensions, codes). Ordered
/// most-specific first so the left-to-right scanner matches whole values.
const LTR_ISLANDS: &[&str] = &[
    "https://atelier-elnour.dz/devis",
    "achats@el-amel-publicite.dz",
    "contact@atelier-elnour.dz",
    "+213 21 23 45 67",
    "+213 21 54 76 89",
    "+213 21 45 67 89",
    "+213 21 63 12 45",
    "NIF: 001987654321098",
    "NIF: 002345678901234",
    "16/00-1234567 B 26",
    "16/00-7654321 B 25",
    "001987654321098",
    "001234567890123",
    "000123456789012",
    "002345678901234",
    "16123456789",
    "DEV-2026-0042 R1",
    "DEV-2026-0044 R1",
    "DEV-2026-0044",
    "DEV-2026-0043",
    "3000 × 1000 mm",
    "2000 × 1000 mm",
    "90 × 50 mm",
    "50 × 90 mm",
    "1 234 567,89 DA",
    "12 500,50 DA",
    "1 000 000 DA",
    "12 500 DA",
    "10 600 DA",
    "9 300 DA",
    "6 400 DA",
    "5 300 DA",
    "5 100 DA",
    "4 200 DA",
    "3 200 DA",
    "2 550 DA",
    "4,20 DA",
    "500 DA",
    "1 234,567",
    "1 250",
    "1 000",
    "19,5 %",
    "1,25 %",
    "50 %",
    "35 %",
    "19 %",
    "5 %",
    "22/12/2026",
    "21/01/2027",
    "05/01/2026",
    "29/02/2024",
    "10:30",
    "Dibond 3mm",
    "2 pièces",
];

fn is_arabic_char(c: char) -> bool {
    matches!(
        c,
        '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{FB50}'..='\u{FDFF}'
    )
}

/// Insert Unicode isolate controls (LRI/PDI around known LTR values in RTL
/// context; RLI/PDI around Arabic runs in LTR context). This is what the
/// production template layer will do for field values; the fixture stores only
/// logical text.
pub fn isolate_text(text: &str, rtl_context: bool) -> String {
    let has_arabic = text.chars().any(is_arabic_char);
    let wrap_ltr = rtl_context || has_arabic;
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        if !rtl_context {
            let first = rest.chars().next().unwrap();
            if is_arabic_char(first) {
                let mut i = 0usize;
                let mut last_arabic_end = 0usize;
                while i < rest.len() {
                    let c = rest[i..].chars().next().unwrap();
                    if is_arabic_char(c) {
                        i += c.len_utf8();
                        last_arabic_end = i;
                    } else if c == ' ' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                out.push('\u{2067}');
                out.push_str(&rest[..last_arabic_end]);
                out.push('\u{2069}');
                rest = &rest[last_arabic_end..];
                continue;
            }
        }
        if wrap_ltr {
            if let Some(pat) = LTR_ISLANDS.iter().find(|p| rest.starts_with(**p)) {
                out.push('\u{2066}');
                out.push_str(pat);
                out.push('\u{2069}');
                rest = &rest[pat.len()..];
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    out
}

fn isolate_case(case: &mut Case) {
    for block in &mut case.blocks {
        match block {
            Block::Title { ar, fr } => {
                if let Some(a) = ar {
                    *a = isolate_text(a, true);
                }
                if let Some(f) = fr {
                    *f = isolate_text(f, false);
                }
            }
            Block::Line { text, rtl, .. } => {
                *text = isolate_text(text, *rtl);
            }
            Block::Bilingual { ar, fr } => {
                *ar = isolate_text(ar, true);
                *fr = isolate_text(fr, false);
            }
            Block::Table { headers, rows, .. } => {
                for cell in headers.iter_mut().chain(rows.iter_mut().flatten()) {
                    if let Some(a) = &mut cell.ar {
                        *a = isolate_text(a, true);
                    }
                    if let Some(f) = &mut cell.fr {
                        *f = isolate_text(f, false);
                    }
                }
            }
            Block::Spacer(_) => {}
        }
    }
}

pub fn read_font(name: &str) -> Vec<u8> {
    let path = fonts_dir().join(name);
    fs::read(&path).unwrap_or_else(|e| panic!("read font {path:?}: {e}"))
}

pub fn write_pdf(candidate: &str, name: &str, bytes: &[u8]) -> PathBuf {
    let path = out_dir(candidate).join(format!("{name}.pdf"));
    fs::write(&path, bytes).unwrap_or_else(|e| panic!("write {path:?}: {e}"));
    path
}

pub fn unused_path_marker(_: &Path) {}
