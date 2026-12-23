# PDF engine spike — Arabic / FR / bilingual (M0-P3.17)

- **Date:** 2026-12-23
- **Corpus:** `tests/fixtures/pdf/` corpus v1 (M0-P3.16): 6 cases (`fr_devis`, `ar_devis`, `bilingual_devis`, `bilingual_bl`, `bidi_stress` with 18 probes, `numeric_formats`)
- **Acceptance basis:** AC-14 and `tests/fixtures/pdf/manifest.json` `acceptance_criteria` (Arabic shaping; Unicode bidi with isolation; RTL table mirroring and AR-above-FR bilingual order; exact numeric display strings; bundled fonts with no system Arabic fonts)
- **Outcome:** **3 of 4 candidates pass all AC-14 criteria in the spike** — Typst 0.15.1, laminapdf 0.9.0, printpdf 0.14.0. **krilla 0.8.2 fails** as a standalone text engine (no bidi/mixed-script line support). No engine is selected here; the choice is M0-P3.18 (ADR-003).

## Candidates and official docs

Each candidate was tested in its own throwaway crate under `spikes/pdf/` (nested standalone workspaces; nothing added to the root workspace or CI). Packages = count in each crate's standalone `Cargo.lock` with the features listed.

| Candidate | Crates tested (resolved) | License | Text stack (resolved) | Packages | Official docs (HTTP 200, checked 2026-12-23) |
| --- | --- | --- | --- | --- | --- |
| Typst | `typst` 0.15.1, `typst-layout` 0.15.1, `typst-pdf` 0.15.1 | Apache-2.0 | `rustybuzz` 0.20.1, `unicode-bidi` 0.3.18, `icu_segmenter`; PDF output via `krilla` 0.8.2 | 299 | https://docs.rs/typst/0.15.1/typst/ · https://docs.rs/typst-layout/0.15.1/typst_layout/ · https://docs.rs/typst-pdf/0.15.1/typst_pdf/ |
| laminapdf | `laminapdf` 0.9.0 (`laminapdf-text` 0.9.0) | MIT OR Apache-2.0 | `harfrust` 0.8.0, `unicode-bidi` 0.3.18, `icu_properties` (`unicode_bidi`), `icu_segmenter`, `skrifa` 0.42.0, `subsetter` 0.2.6 | 106 | https://docs.rs/laminapdf/0.9.0/laminapdf/ |
| printpdf | `printpdf` 0.14.0 (`default-features = false`, `features = ["text_layout"]`) | MIT AND BSD-3-Clause | `LineShaper`/`shape_line` via `azul-layout` 0.0.24, `unicode-bidi` 0.3.18 | 123 | https://docs.rs/printpdf/0.14.0/printpdf/ |
| krilla | `krilla` 0.8.2 | MIT OR Apache-2.0 | `rustybuzz` 0.20.1, `skrifa` 0.42.1, `subsetter` 0.2.6; `draw_text` documented as single-script, no BIDI, no fallback | 77 | https://docs.rs/krilla/0.8.2/krilla/ |

## Harness

- **Location:** `spikes/pdf/` (throwaway; see `spikes/pdf/README.md`). Crates: `corpus` (shared loader/model, lib `pdf_spike`), `typst-spike`, `laminapdf-spike`, `printpdf-spike`, `krilla-spike`.
- **Corpus loading:** the shared `corpus` crate reads all 6 fixture JSON files. The fixtures contain logical-order text only. Before rendering, the shared adapter wraps known LTR field values (amounts, dates, codes, phone, email, URL, fiscal IDs, dimensions, `2 pièces`) in Unicode isolates U+2066…U+2069 and Arabic runs inside LTR lines in U+2067…U+2069 — the field-level isolation the production template layer would apply. All candidates receive the same isolated strings.
- **Bundled fonts:** `spikes/pdf/fonts/` contains IBM Plex Sans Regular/Bold and IBM Plex Sans Arabic Regular/Bold TTF files with their OFL 1.1 texts. Each renderer reads only these bytes: Typst `World` exposes only those 4 fonts; laminapdf `font_bytes`; printpdf `ParsedFont::from_bytes`; krilla `Font::new`. Lines containing Arabic use IBM Plex Sans Arabic (it covers Latin too).
- **Typst renderer:** generates a `.typ` document per case (native page/text settings, headings, `table` with mirrored RTL columns and AR-above-FR cells) and compiles `PagedDocument` → `typst_pdf::pdf`. Fixed `Datetime` keeps output deterministic.
- **Manual renderers (laminapdf, printpdf, krilla):** iterate the shared block model (title, line, bilingual AR+FR pair, table, spacer), use the same column fractions `[0.58, 0.08, 0.10, 0.12, 0.12]`, mirror columns for RTL, end-align numeric cells, and use a shared conservative pagination estimate.
  - laminapdf: `Builder::new(BuildOptions::new())`, `Surface::text_box` with `TextBoxOptions` direction/align/line-height/overflow clip; absolute `Alignment::{Left,Right}`; numeric cells in RTL tables forced `Direction::LeftToRight`. Table rules are horizontal lines drawn by the harness.
  - printpdf: `LineShaper::shape` + `show_placed_glyphs` inside `StartTextSection`/`SetTextMatrix`; right-aligned lines positioned using the shaped `line.width`. One font per shaped line (IBM Plex Sans Arabic whenever the line contains Arabic). No table borders drawn.
  - krilla: `surface.draw_text(Point, font, size, text, false, TextDirection::Auto)` at a left margin; no wrapping, alignment or borders.
- **Inspection:** all 24 PDFs were rasterized with PDFium (`pypdfium2` 5.16.0, scale 1.6; zoom crops at 3–6×) and text-extracted with `pypdf`; font objects were inspected (`/Subtype`, `/FontDescriptor` `/FontFile*`, `/ToUnicode`). PDFium `get_charbox` x-order was used as a supporting check for Typst/laminapdf; visual inspection of the rendered images is the authority. For printpdf, PDFium charbox grouping does not reflect visual order (text clusters are emitted differently), so printpdf was judged visually and via `pypdf` text; its visual output is correct.

## AC-14 results matrix

| AC-14 criterion | Typst 0.15.1 | laminapdf 0.9.0 | printpdf 0.14.0 | krilla 0.8.2 |
| --- | --- | --- | --- | --- |
| 1. Arabic shaping (contextual forms, ligatures, hamza; no tofu/reversed letters) | PASS | PASS | PASS | PASS (single-script lines only) |
| 2. Bidi + isolation (18 `bidi_stress` probes, bilingual mixed lines, RTL numeric lines) | PASS | PASS | PASS | **FAIL** |
| 3. RTL tables (mirrored columns, end-aligned numeric columns, AR above FR) | PASS | PASS | PASS | **FAIL** |
| 4. Numeric display strings exact (money, dates, qty, %, amounts in words; Western digits) | PASS | PASS | PASS | **FAIL** (plain LTR lists OK; numbers in RTL lines reversed) |
| 5. Bundled fonts, no system Arabic fonts | PASS | PASS | PASS | PASS |
| **Overall** | **PASS** | **PASS** | **PASS** | **FAIL** |

## Candidate findings

### Typst 0.15.1 — PASS all five criteria

- **Outputs:** 6 PDFs, 1 page each, 27–53 KB.
- **Shaping:** Arabic contextual forms, lam-alef/lam-alef-hamza ligatures and hamza forms render correctly in `ar_devis`, `bilingual_devis`, `bilingual_bl`, `bidi_stress` probe 17 and the Arabic amount-in-words; no tofu or reversed single-script lines.
- **Bidi/mixed direction:** all 18 probes are visually correct: e.g. `المادة: Dibond 3mm`, `لوحة إعلانية Dibond 3mm — 2000 × 1000 mm`, `المرجع: DEV-2026-0042 R1`, `المبلغ: 12 500 DA`, `4,20 DA`, dates `22/12/2026` / `21/01/2027`, phone `+213 21 23 45 67`, `contact@atelier-elnour.dz`, `https://atelier-elnour.dz/devis`, four fiscal IDs, `2 pièces`, `5 %`, `10 600 DA — 5 300 DA — 5 300 DA`, `Devis pour مؤسسة الأمل للطباعة والإشهار — DEV-2026-0044 R1`, mixed product names, and `22/12/2026 … 10:30` with the colon attached to the Arabic label.
- **RTL tables / bilingual order:** native mirrored tables in `ar_devis`, `bilingual_devis`, `bilingual_bl`: Description at the right/start edge, Total at the left edge, numeric columns end-aligned; bilingual cells show Arabic above French; full grid borders rendered by Typst; deposit (`5 300 DA`) / remaining (`5 300 DA`) / total (`10 600 DA`) lines correct.
- **Numeric formats:** all fixture display strings (9 money, 4 dates, 7 quantities, 5 percentages, 6 amounts in words FR/AR) match exactly; 0 Arabic-Indic digits.
- **Fonts/extraction:** 1–4 subset-embedded `/Type0` fonts per PDF (`IBM Plex Sans` regular/bold, `IBM Plex Sans Arabic` regular/bold), all `embedded=True`, all with `/ToUnicode`; no U+FFFD; Arabic/Latin extract successfully. Observation: `pypdf` returns Typst's Arabic runs in visual word order (extraction-order artifact; rendered output is correct).
- **Integration notes:** highest-level API (layout, tables, pagination, bidi/shaping all built in) but heaviest dependency closure (299 packages, includes the Typst compiler/stdlib); needs a `World` implementation and markup generation. `typst-pdf` itself uses `krilla` 0.8.2 as its PDF backend after Typst resolves layout/bidi.

### laminapdf 0.9.0 — PASS all five criteria

- **Outputs:** 6 PDFs, 17–37 KB; 1 page each except `numeric_formats` at 2 pages (the shared manual pagination heuristic moved the 4 RTL lines to page 2; content is correct — not a library limitation).
- **Shaping:** HarfRust shaping matches Typst's visual results across Arabic words, ligatures and hamza forms; no tofu.
- **Bidi/mixed direction:** all 18 probes visually correct with the same ordering/alignment as Typst (`Dibond 3mm`, `2000 × 1000 mm`, `DEV-2026-0042 R1`, `12 500 DA`, `4,20 DA`, dates, phone, email, URL, fiscal IDs, `2 pièces`, `5 %`, `10 600 DA / 5 300 DA / 5 300 DA`, Arabic inside the French line, punctuation/colon).
- **RTL tables / bilingual order:** table geometry is drawn manually with `text_box` and absolute `Alignment::{Left,Right}`: columns mirrored (Description right, Total left), numeric columns end-aligned, AR above FR in bilingual cells; `ar_devis`, `bilingual_devis`, `bilingual_bl` all correct. Harness draws horizontal rules only (no vertical cell grid). API note: `text_box` clips a whole line when the box height is below the Arabic line metrics (`Overflow::Clip`); the harness uses 26 pt cell boxes (not 12 pt) — a caller must size boxes from font metrics/line height.
- **Numeric formats:** all display strings match exactly; 0 Arabic-Indic digits; RTL numeric lines correct (`المجموع الإجمالي: 12 500 DA`, `التاريخ: 22/12/2026`, `الكمية: 1 000 قطعة`, `نسبة التخفيض: 5 %`).
- **Fonts/extraction:** all fonts subset-embedded `/Type0` with `/ToUnicode`; no U+FFFD; `pypdf` extracts logical-order Arabic and Latin text.
- **Integration notes:** purpose-built text stack (HarfRust + unicode-bidi/ICU segmentation + subsetting) with the smallest passing dependency closure (106 packages); `laminapdf-text` provides shaping, bidi, line breaking and ToUnicode. Tables, borders and pagination are application/template work; version 0.9.0 is young — API stability/maintenance belongs in ADR-003.

### printpdf 0.14.0 — PASS all five criteria

- **Outputs:** 6 PDFs, 21–43 KB; 1 page each except `numeric_formats` at 2 pages (same manual pagination heuristic; the 4 RTL lines are on page 2 and correct).
- **Shaping:** `LineShaper::shape` applies joined Arabic forms, ligatures, kerning and mark positions; all Arabic content renders correctly, no tofu.
- **Bidi/mixed direction:** `shape_line`/`LineShaper` determines direction from the first strong letter and shapes each run in its own direction; harness-provided isolates are honored. All 18 probes are visually correct (same ordering/alignment as Typst/laminapdf), including LTR islands in RTL lines, RTL right-alignment, Arabic inside the French line, and punctuation.
- **RTL tables / bilingual order:** manual column placement mirrors columns, end-aligns numeric cells and places Arabic above French; `ar_devis`, `bilingual_devis`, `bilingual_bl` correct. Harness draws no table borders (template work); values and labels exact.
- **Numeric formats:** all display strings match exactly; 0 Arabic-Indic digits; RTL numeric lines correct.
- **Fonts/extraction:** all fonts subset-embedded `/Type0` with `/ToUnicode`; no U+FFFD; `pypdf` extracts logical-order Arabic including mixed strings. Observation: PDFium `get_charbox` grouping for printpdf is not in visual order (per-cluster text emission), while the rendered page is correct — downstream copy/search/extraction behaviour should be rechecked with any future production integration.
- **Integration notes:** requires the `text_layout` feature for `LineShaper`/`shape_line` (tested with default features off to avoid the HTML/`rust-fontconfig` stack); still brings `azul-layout` 0.0.24 (123 packages). `shape_line` handles one line in one font (`MAX_LINE_BYTES` 65 536): mixed-script lines either use a single font covering both scripts (harness uses IBM Plex Sans Arabic for any line containing Arabic, so the Latin part uses the Arabic family's Latin glyphs) or must be split into runs manually. Layout, line wrapping, tables, borders and pagination are manual.

### krilla 0.8.2 — FAIL AC-14 (shaping PASS; bidi/RTL tables/RTL numeric lines FAIL)

- **Outputs:** 6 PDFs, 20–43 KB; 1 page each.
- **Documented limitation:** `krilla` 0.8.2 `Surface::draw_text` docs state it "will not perform BIDI resolution and only supports a single script" and uses only the one font provided (no fallback); `Surface::draw_glyphs` docs require the caller to supply bidi, font fallback and text layout logic. Harness used `draw_text(..., TextDirection::Auto)`.
- **Shaping:** single-script Arabic lines shape correctly (contextual forms, ligatures, hamza); probe 17 (`arabic_with_hamza_and_ligatures`) renders properly.
- **Bidi failures observed visually** (same isolated input as the other candidates): in `bidi_stress` probes 1–16 and 18 the LTR islands inside RTL lines are reversed — `mm3 dnobiD`, `mm 0001 × 0002`, `1R 2400-6202-VED`, `AD 005 21`, `AD 02,4`, `6202/21/22`, `7202/10/12`, `76 54 32 12 312+`, `zd.ruonle-reileta@tcatnoc`, `sived/zd.ruonle-reileta//:sptth`, reversed fiscal IDs, `secèip 2`, `% 5`, `AD 003 5 … AD 006 01`; probe 15 reverses the Arabic run inside the French line; probes 16/18 reverse dimensions/dates (`mm 0001 × 0002`, `6202/21/22`). In `ar_devis` the header email/phone/fiscal IDs and dates are reversed, and bilingual table cells show reversed mixed content (e.g. `mm 0001 × 0003 — mm3 dnobiD`, `AD 006 01`).
- **RTL tables:** krilla offers no table/layout/alignment API; the harness's manual cell placement cannot compensate for the reversed mixed content, so column mirroring/end-alignment and cell values fail visually.
- **Numeric formats:** plain LTR numeric lists extract/display exactly, but RTL lines containing numbers render reversed (`AD 005 21`, `6202/21/22`, `000 1`, `% 5`) — criterion fails in RTL context.
- **Fonts/extraction:** all fonts subset-embedded `/Type0` with `/ToUnicode`; passes the bundled-font criterion; Arabic characters extract, but visual order is wrong for mixed lines.
- **Conclusion:** krilla is a low-level PDF writing backend (used under `typst-pdf`), not an AC-14-capable standalone text engine without an added bidi + layout layer (not evaluated in this spike).

## Cross-candidate observations

- **Fonts:** across all 24 PDFs, every font object is an embedded subset `/Type0` font with `/FontFile*` and `/ToUnicode`; 0 Arabic-Indic digits and no U+FFFD in extracted text. Only the bundled OFL IBM Plex TTF bytes were loaded by the harness; no system font lookup is performed. This is the evidence for "no system Arabic fonts needed" (self-contained PDFs); a clean-VM-without-Arabic-fonts run was not performed in this spike.
- **Exact numeric strings:** all 9 money, 4 date, 7 quantity, 5 percentage and 6 amount-in-words strings from `numeric_formats.json` were confirmed visually and in extracted text for all candidates; krilla only diverges on numbers inside RTL lines due to bidi ordering.
- **Visual parity of the three passing candidates:** Typst, laminapdf and printpdf produce equivalent text, ordering and alignment on all 6 cases (including AR-above-FR bilingual blocks, `Dibond 3mm` + Arabic client name, RTL mirroring, and numeric islands). Differences are layout ownership (Typst native tables vs manual geometry), cell borders (Typst full grid; laminapdf horizontal rules; printpdf none), pagination (manual heuristic splits `numeric_formats` in laminapdf/printpdf), single-font lines in printpdf, and text extraction ordering (Typst returns Arabic runs in visual order via pypdf; laminapdf/printpdf logical; PDFium charbox quirk for printpdf).
- **Isolation:** all candidates received the same adapter-level isolates; Typst, laminapdf and printpdf keep LTR islands intact inside RTL text and Arabic runs intact inside LTR text. krilla ignores the isolates because it performs no bidi resolution.
- **Not evaluated here:** performance/memory/soak, PDF/A, tagged PDF/accessibility, encryption/redaction, WASM, incremental saves, viewers other than PDFium, printed/hardcopy output, golden-image hashing, and production template/design rendering.

## Input for ADR-003 (M0-P3.18)

- **AC-14-passing candidates on corpus v1:** Typst 0.15.1, laminapdf 0.9.0, printpdf 0.14.0.
- **Rejected on AC-14 evidence:** krilla 0.8.2 as a standalone text engine (no bidi/mixed-script support; would require an external bidi/layout layer). Note `typst-pdf` uses krilla internally as its PDF backend.
- **Trade-offs for the ADR:** Typst = highest-level integrated layout/tables/pagination/bidi but largest dependency closure (299 packages) and compiler/world integration; laminapdf = dedicated programmatic PDF builder with HarfRust shaping/bidi/line breaking/ToUnicode and 106 packages, but manual table/border/pagination geometry and a young 0.9.0 API; printpdf = passes with `text_layout`/azul-layout (123 packages), manual layout/tables, one font per shaped line, no table borders.
- No PDF dependency has been added to the root workspace, app crates or CI; `spikes/pdf/` is a throwaway harness. **User docs: no change.**
