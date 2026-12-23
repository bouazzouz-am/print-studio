# PDF engine spike harness (M0-P3.17 — throwaway)

Standalone harness used to evaluate four Rust PDF candidates against the
fixed corpus in `tests/fixtures/pdf/` for AC-14 (Arabic shaping, bidi,
RTL/bilingual tables, numeric formats, bundled fonts). Results:
`docs/dev/spikes/pdf-arabic.md`.

The crates under this directory are **not** part of the root Cargo workspace
or CI. Each has its own `[workspace]` so their dependency trees stay isolated
(Typst 0.15.1 and krilla 0.8.2 resolve different `skrifa` versions and cannot
share one workspace lockfile). `spikes/pdf/out/` and each crate's `target/`
are git-ignored.

| Crate | Candidate | Notes |
| --- | --- | --- |
| `corpus/` | — | Shared corpus loader (`tests/fixtures/pdf/`), block model, pagination helper, bundled-font loader |
| `typst-spike/` | Typst 0.15.1 + typst-layout/typst-pdf 0.15.1 | Native markup, tables and pagination |
| `laminapdf-spike/` | laminapdf 0.9.0 | `text_box` layout; manual page/table geometry |
| `printpdf-spike/` | printpdf 0.14.0 (`default-features = false`, `text_layout`) | `LineShaper`/`show_placed_glyphs`; manual layout |
| `krilla-spike/` | krilla 0.8.2 | Low-level `draw_text`; manual layout |

Fonts in `fonts/` are the bundled OFL 1.1 IBM Plex Sans / IBM Plex Sans Arabic
files (plus their OFL license texts); the harness reads only these files and
never queries system fonts. The corpus adapter wraps known LTR field values in
Unicode isolates (U+2066…U+2069) and Arabic runs inside LTR lines in U+2067…U+2069
before handing text to each renderer.

## Regenerate outputs

Run from each crate directory (PowerShell example):

```powershell
$base = "C:\Users\moham\OneDrive\Documents\print-studio\spikes\pdf"
foreach ($c in @("typst-spike", "laminapdf-spike", "printpdf-spike", "krilla-spike")) {
  Set-Location (Join-Path $base $c)
  cargo run --offline
}
```

Each crate writes `out/<candidate>/<case>.pdf` (6 cases per candidate, 24 PDFs
total). The PNG/text/zoom inspection artifacts in `out/` were produced with
`pypdfium2` / `pypdf` / Pillow from a temporary Python environment; they are
local evidence only and not committed.
