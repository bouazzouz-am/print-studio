# PDF test corpus (M0-P3.16)

Fixed, deterministic sample content for the M0 PDF-engine spike (M0-P3.17, AC-14) and later golden-image tests (PRD §15). The corpus is **content only**: it does not select a PDF engine and contains no production templates.

## Files

| File | Case | Language / direction | What it covers |
| --- | --- | --- | --- |
| `manifest.json` | — | — | Corpus version, file index, display format rules, case metadata, coverage matrix, AC-14 acceptance criteria |
| `fr_devis.json` | `fr_devis` (devis) | `fr` / LTR | Latin shaping (accents, symbols), LTR table, exact numeric formats, amount in words (FR), payment terms, signature, footer |
| `ar_devis.json` | `ar_devis` (devis) | `ar` / RTL | Arabic shaping (contextual forms, lam-alef, lam-alef-hamza, hamza forms), RTL table, bidi-isolated amounts/dates/codes, amount in words (AR) |
| `bilingual_devis.json` | `bilingual_devis` (devis) | `fr_ar` / RTL | AC-14: Arabic client name `مؤسسة الأمل للطباعة والإشهار` (`El Amel Publicité`) + Latin product code `Dibond 3mm`; Arabic above French per block; RTL table; mixed-direction descriptions |
| `bilingual_bl.json` | `bilingual_bl` (BL) | `fr_ar` / RTL | Bilingual bon de livraison with deposit received (`الدفعة المستلمة` / `Acompte reçu`) and reste à payer (`الباقي للدفع` / `Reste à payer`), reference to devis, RTL table |
| `bidi_stress.json` | `bidi_stress` (probe) | `ar` / RTL + LTR contexts | 18 standalone logical-order probes: Latin codes, dimensions, dates, amounts, phone, email, URL, fiscal IDs, parentheses, percentages, Arabic inside French, hamza/ligatures, punctuation |
| `numeric_formats.json` | `numeric_formats` (probe) | `fr_ar` / LTR + RTL lines | Exact display strings for money (9), dates (4), quantities (7), percentages (5), amounts in words FR/AR (6), RTL lines containing numbers (4) |

## Display format rules

- Western digits `0–9` only; never Arabic-Indic digits.
- Dates `DD/MM/YYYY` with zero padding.
- Money: thousands grouped with U+0020, comma decimal with exactly two digits only when centimes are non-zero, suffix ` DA` (`12 500 DA`, `4,20 DA`, `0,05 DA`). Documents render `DA`, not `د.ج`.
- Quantities: thousands grouped with U+0020, comma decimal with trailing zeros trimmed (`1`, `1,5`, `1 234,567`).
- Percentages: trailing zeros trimmed, followed by U+0020 + `%` (`5 %`, `19,5 %`).
- Documents never show cost or margin fields; no fixture contains such fields.

## AC-14 coverage

| AC-14 requirement | Where it is exercised |
| --- | --- |
| Arabic shaping (contextual forms, ligatures, hamza) | `ar_devis`, `bilingual_devis`, `bilingual_bl`, `bidi_stress` (`arabic_with_hamza_and_ligatures`), `numeric_formats.amount_in_words` |
| Bidi order and isolation for mixed-direction runs | `bidi_stress` (all probes), `bilingual_devis` / `bilingual_bl` descriptions and amounts, `numeric_formats.rtl_lines_with_numbers` |
| Arabic client name + Latin product code (`Dibond 3mm`) | `bilingual_devis` (`ac14`, client block, both line descriptions), `bilingual_bl` lines, `bidi_stress` probes `latin_product_code_in_rtl` / `latin_product_code_and_dimensions` |
| RTL table layout (mirrored columns, end-aligned numerics) | `ar_devis`, `bilingual_devis`, `bilingual_bl` (`table.direction = "rtl"`) |
| Bilingual ordering (AR above FR per block) | `bilingual_devis`, `bilingual_bl` (`bilingual_order = "ar_above_fr"`) |
| Numeric formats (money, dates, qty, %, amounts in words) | `numeric_formats` + totals/lines in every document fixture |
| Bundled fonts / no system Arabic fonts | Every case: all glyphs (Arabic + Latin) must render from bundled fonts on a clean Windows machine |

## Using the corpus

- Probes in `bidi_stress.json` and `numeric_formats.json` store **logical-order** text (as entered); the renderer must resolve direction with Unicode bidi and isolation. No directional control characters are embedded.
- Document fixtures carry `checks` describing observable pass/fail criteria, probes carry `expect` notes per line, and `manifest.json` lists the AC-14 acceptance criteria; the spike report (`docs/dev/spikes/pdf-arabic.md`, M0-P3.17) records per-candidate results against them.
- Changing a fixture changes golden images later: bump `corpus_version` in `manifest.json` when content changes after the first baseline.
- Totals are consistent across fixtures: line `qty_milli × unit_price_centimes / 1000 = total_centimes`, sum of lines equals `totals.total_centimes`, and BL deposit + remaining equals total.
