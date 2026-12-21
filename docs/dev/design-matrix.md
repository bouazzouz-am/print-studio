# Design Matrix — 10 Proposals (M0-P2.1)

Phase 2 gate. Text only: no previews, no components, no code. Pick one number (mixing allowed) and it is locked in `docs/dev/design.md` (M0-P2.2). Nothing in Phase 3 starts before that lock.

## Inputs

- **Users:** Gérant (all screens, costs/margins), Commercial (quotes, clients, no cost/margin fields), Opérateur (simplified "Mes travaux", no prices). Three different densities of information on the same app.
- **Main screen:** keyboard-first devis editor (add line, Tab through dimensions/qty, live total) plus a role-aware dashboard. Secondary: catalog, stock, jobs, payments, PDF issue.
- **Platform:** Windows desktop (Tauri), mouse + keyboard, no touch assumption, minimum 1280×800, typical 1366×768 and 1920×1080. No internet at runtime.
- **Languages:** FR (LTR) and AR (RTL) per user; layout mirrors; Western digits `0–9`; money `12 500 DA`; `DD/MM/YYYY`; bundled fonts only.
- **Brand assets:** none yet. All proposals use a neutral logo slot; identity is carried by tokens and type, not a logo.
- **Hard constraints for all 10:** built from shadcn/ui primitives installed by CLI (Base UI / `base-nova` per ADR-005), themed only through CSS variables, no hand-edited `components/ui/`, no new UI library, light **and** dark tokens both defined, font-scale setting supported, contrast targets met.

## Proposals

| # | Name | Visual direction | Density | Contrast / theme | Layout | Type and accent | Identity in one line | Trade-off |
|---|---|---|---|---|---|---|---|---|
| 1 | Atelier Clair | Warm paper, ink, quiet workshop light; hairline rules instead of cards | High (36 px rows) | Light-first, warm neutral; body ≥ 7:1 | Left rail 232 px + sticky top bar | IBM Plex Sans / Plex Sans Arabic; ink indigo accent; 6 px radius | A well-kept workbench: warm paper, precise ink | Warm neutrals can look "soft" on cheap TN panels |
| 2 | Nuit d'encre | Dark-first, near-black slate, amber signal, terminal calm | High (34 px rows) | Dark-first, high contrast; body ≥ 7:1 | 56 px icon rail + command palette, docked inspector | Inter + JetBrains Mono numerals; amber accent; 2 px radius | The night shift: one command away from anything | Dark UI in a bright shop floor; printed previews read oddly |
| 3 | Cartouche | Editorial print-shop: serif headings, page margins, registration red | Medium-low (44 px rows) | Light paper, near-black; body ≥ 10:1 | Master-detail 2-pane, no rail | Source Serif 4 + Naskh AR headings, Inter body; red accent; 0 radius | A printed quote on a drafting table | Serif + whitespace costs rows; slower for 20-line quotes |
| 4 | Grille | Swiss grid: visible alignment, teal signal, cool paper | Medium (38 px rows) | Light cool grey-blue; body ≥ 7:1 | Top nav + breadcrumb, 3-pane editor | Inter Tight + Noto Kufi AR headings; teal accent; 4 px radius | Everything on the grid, nothing arbitrary | Grid ornament adds visual noise at 1280 px |
| 5 | Souk | Warm sand, deep green, bilingual labels always visible | Medium (40 px rows) | Light warm, AAA body ≥ 7:1 | No sidebar: segmented top tabs + centered 2-column workspace | Rubik (Latin + Arabic); deep green accent; 10 px radius | Both languages side by side, equally first-class | Dual labels eat horizontal width; noisy for FR-only staff |
| 6 | Terminal Densité | Spreadsheet discipline: chrome almost absent, data only | Ultra-high (28 px rows) | Light white/blue, minimal chrome; body ≥ 7:1 | Full-width data grid + bottom status bar, inline edit | Inter 12–13 px, tabular everywhere; blue accent; 2 px radius | A ledger that happens to print | 12 px type fails older eyes; accessibility risk |
| 7 | Bento Atelier | Soft lavender-grey, rounded bento cards, friendly | Medium (40 px rows) | Light lavender; body ≥ 7:1 | Bento dashboard + 240 px sidebar, editor as focused route | Tajawal (Latin + Arabic), rounded; violet accent; 16 px radius | A calm cockpit of small, readable tiles | Cards and radii cost space; least "serious" for a Gérant |
| 8 | Contraste Max | Pure black on pure white, cyan focus, oversized targets | Low (52 px rows) | AAA everywhere, body ≥ 12:1 | Single column, one task per screen, wizard steps | Noto Sans + Noto Sans Arabic 16 px base; cyan focus; 8 px radius | Unmistakable at arm's length, on any screen | Low density: more scrolling, slower power users |
| 9 | Compact Pro | Classic business chrome: ribbon, tree, tabs, dense | High (34 px rows) | Light grey chrome + classic blue; body ≥ 7:1 | Tree nav 260 px + tabbed workspace + ribbon | Source Sans 3 + Noto Sans Arabic 13 px; blue accent; 3 px radius | The familiar Windows business app, done properly | Ribbon composition is the heaviest build; looks dated |
| 10 | RTL d'abord | Arabic-first calm: Naskh body, ivory, generous leading | Medium-low (42 px rows) | Light ivory, AAA; body ≥ 9:1 | Right nav (mirrors left in FR) + editor + preview drawer | Inter Latin + Noto Naskh Arabic body; sky blue accent; 8 px radius | Designed in Arabic, then mirrored — not the reverse | FR users get a right-side nav; every screen must be checked twice |

## Detail per proposal

Each entry lists: shell, quote editor pattern, data display, candidate tokens (measured contrast recorded at lock), type, density/shape, states, RTL notes, trade-off. Hex values are candidates, not locked tokens.

### 1 — Atelier Clair

- **Shell:** fixed left rail 232 px (Dashboard, Devis, Clients, Catalogue, Stock, Production, Rapports, Réglages), collapsible to 64 px icons; sticky top bar with global search, agency name, language toggle, user menu.
- **Quote editor:** full-width table, one row per line; totals pinned bottom-right; catalog opens as a right sheet.
- **Data display:** hairline dividers, no card shadows, sticky table headers, zebra only on hover.
- **Tokens:** light `bg #FAF9F6 · surface #FFFFFF · fg #17181C · muted #5B6070 · border #E2E0D9 · primary #2B3A8F`; dark `bg #14151A · surface #1C1E25 · fg #F2F1EC · border #2E313B · primary #9AA8FF`.
- **Type:** IBM Plex Sans 14 px base, tabular numerals, Plex Sans Arabic for AR; 1.25 scale.
- **Density/shape:** 36 px rows, 8/12 px padding, 6 px radius, 1 px borders, no elevation except sheets/dialogs.
- **States:** inline banners for stock shortage and below-floor; red text + icon for `PIECE_TOO_WIDE`; amber "à vérifier" badge.
- **RTL:** rail moves right, icons mirror, search field mirrors, numerals stay LTR-isolated.
- **Trade-off:** warm neutrals can band on cheap TN panels; verify at 1366×768.

### 2 — Nuit d'encre

- **Shell:** 56 px icon rail (tooltips), no top bar; `Ctrl+K` command palette is the primary navigation; context inspector docked right.
- **Quote editor:** full-bleed editable grid, line numbers, keyboard-first; palette for adding catalog items.
- **Data display:** monospace/tabular for every number and code; dim secondary text, bright primary values.
- **Tokens:** dark `bg #0E1013 · surface #171A1F · fg #E8E6E3 · muted #9AA1AC · border #262B33 · primary #F0A63C`; light `bg #FAFAF8 · surface #FFFFFF · fg #14161A · border #E3E1DC · primary #8A5A00`.
- **Type:** Inter 13 px base, JetBrains Mono for amounts/codes/dates, uppercase micro-labels 11 px tracked.
- **Density/shape:** 34 px rows, 2 px radius, 1 px borders, elevation only on palette and dialogs.
- **States:** amber left-border banners, icon + text (never color alone); destructive actions in a red-tinted dialog with typed reason.
- **RTL:** rail right, palette anchored to reading start, mono runs wrapped in bidi isolation.
- **Trade-off:** dark UI in a bright workshop; PDF previews sit oddly next to dark chrome; needs a strong light fallback.

### 3 — Cartouche

- **Shell:** 2-pane master-detail, no persistent rail; list 38 % / document 62 %; section tabs inside the document pane; page-like margins (32 px).
- **Quote editor:** document metaphor — quote lines as a ruled table on a "page", totals block bottom-right, issue button as a stamp-like primary.
- **Data display:** serif section headings, thin rules, generous line-height, no zebra, no cards.
- **Tokens:** light `bg #FBFAF7 · surface #FFFFFF · fg #111111 · muted #5A5A5A · border #DAD6CC · primary #B3261E`; dark `bg #131313 · surface #1B1B1B · fg #F4F1EA · border #2C2C2C · primary #FF8A80`.
- **Type:** Source Serif 4 headings (Latin) + Noto Naskh Arabic headings; Inter 15 px body; lining tabular numerals.
- **Density/shape:** 44 px rows, 0 radius, 1 px rules, zero elevation, wide margins.
- **States:** margin notes (small serif italic) for warnings; inline error under the offending dimension field.
- **RTL:** document pane mirrors fully; serif/Naskh pairing keeps both scripts editorial; totals block flips.
- **Trade-off:** lowest rows-per-screen; a 20-line quote needs scrolling; slowest for high-volume quoting.

### 4 — Grille

- **Shell:** top nav with breadcrumb; 3-pane quote editor: catalog drawer 280 px, lines flexible, totals rail 320 px; visible 12-column alignment.
- **Quote editor:** lines grid aligned to columns (designation, dims, qty, unit price, total); totals rail always visible.
- **Data display:** column headers aligned across panes, tabular figures, subtle grid lines, teal used only for state and focus.
- **Tokens:** light `bg #F5F7F9 · surface #FFFFFF · fg #12181F · muted #55606B · border #DCE3E8 · primary #0F766E`; dark `bg #0F1418 · surface #171E24 · fg #E9EEF2 · border #2A343C · primary #5EEAD4`.
- **Type:** Inter Tight 14 px, Noto Kufi Arabic headings, tabular numerals, 1.2 scale.
- **Density/shape:** 38 px rows, 4 px radius, 1 px borders, elevation on drawers only.
- **States:** inline validation with column-aligned error text; teal focus ring 2 px + 2 px offset.
- **RTL:** panes mirror (catalog right), column order reverses, breadcrumb direction flips.
- **Trade-off:** alignment ornament becomes noise at 1280 px; three panes crowd a 1366-wide screen.

### 5 — Souk

- **Shell:** no sidebar; segmented top tabs (Devis · Clients · Catalogue · Stock · Production) + centered 2-column workspace (catalog strip left, editor right); bottom action bar for the current document.
- **Quote editor:** lines with always-visible FR + AR labels (`Désignation / التسمية`), catalog as horizontal chips by category.
- **Data display:** medium-weight tables, 1 px borders, soft green selected rows, status as filled pills.
- **Tokens:** light `bg #FBF6EC · surface #FFFFFF · fg #1A1A17 · muted #5E5A4E · border #E4DCC9 · primary #1F5C3D`; dark `bg #14130F · surface #1D1B15 · fg #F3EEE2 · border #322E24 · primary #7FD1A4`.
- **Type:** Rubik (Latin + Arabic) 14 px, semibold labels, tabular numerals, 1.25 scale.
- **Density/shape:** 40 px rows, 10 px radius, 1 px borders, soft elevation on pills and sheets.
- **States:** dual-language warning banners; below-floor price shown as a bordered pill with icon.
- **RTL:** full mirror; dual labels stack gracefully when width is tight; chips wrap.
- **Trade-off:** dual labels cost width and calm; the green accent risks reading as "success" everywhere.

### 6 — Terminal Densité

- **Shell:** thin toolbar (filters, search, actions) + full-width data grid + bottom status bar (row count, totals, selection sum); no sidebar, nav via a compact dropdown.
- **Quote editor:** editable grid with frozen header, inline cell editing, `Tab`/`Enter` traversal, formula-free totals row.
- **Data display:** 28 px rows, no zebra, hairline column separators, right-aligned numbers, monospace-free but strictly tabular.
- **Tokens:** light `bg #FFFFFF · surface #FFFFFF · fg #0B0F14 · muted #4A5560 · border #D5DBE1 · primary #1D4ED8`; dark `bg #0B0E12 · surface #101419 · fg #E6EBF0 · border #242B33 · primary #60A5FA`.
- **Type:** Inter 12–13 px, 11 px uppercase column heads, tabular numerals, 1.15 scale.
- **Density/shape:** 28 px rows, 2 px radius, 1 px borders, no elevation.
- **States:** status-bar messages instead of banners for recoverable issues; modal only for destructive actions.
- **RTL:** grid mirrors column order; frozen columns flip; numbers stay LTR.
- **Trade-off:** 12 px type is an accessibility risk and needs a font-scale escape hatch; least friendly for occasional users.

### 7 — Bento Atelier

- **Shell:** 240 px sidebar + bento dashboard (tiles: devis en attente, travaux en cours, stock bas, reste à encaisser); quote editor as a focused full-route with a sticky summary card.
- **Quote editor:** line cards grouped by product, each card with dims/qty/variant, totals in a sticky right card.
- **Data display:** rounded cards, soft shadows, generous padding, 2-line row summaries.
- **Tokens:** light `bg #F7F5FB · surface #FFFFFF · fg #191722 · muted #5D5A6B · border #E5E1F0 · primary #6D4AC7`; dark `bg #121017 · surface #1B1822 · fg #F1EEF8 · border #2E2A3A · primary #B9A2FF`.
- **Type:** Tajawal (Latin + Arabic) 15 px, rounded terminals, 1.3 scale, tabular numerals.
- **Density/shape:** 40 px rows, 16 px radius, soft 1 px borders, elevation 1–2.
- **States:** friendly empty states with a next action; warning cards with icon + plain-language sentence.
- **RTL:** sidebar right, bento flows RTL, card shadows symmetric.
- **Trade-off:** cards and radii consume space; can read as consumer-grade to a Gérant; weakest for dense 20-line quotes.

### 8 — Contraste Max

- **Shell:** single column, max-width 880 px centered, one primary task per screen; persistent step indicator for wizard flows; no sidebar (nav via a full-screen menu).
- **Quote editor:** one line at a time in a large form, with a read-only summary list below; "Ajouter une ligne" is the only primary action.
- **Data display:** 2 px borders, no zebra, no color coding except focus and error, large hit targets.
- **Tokens:** light `bg #FFFFFF · surface #FFFFFF · fg #000000 · muted #333333 · border #000000 · primary #000000 · focus #007A8A`; dark `bg #000000 · surface #000000 · fg #FFFFFF · border #FFFFFF · primary #FFFFFF · focus #7FE3EF`.
- **Type:** Noto Sans + Noto Sans Arabic, 16 px base, 1.5 line-height, 1.4 scale, tabular numerals.
- **Density/shape:** 52 px rows, 8 px radius, 2 px borders, no elevation.
- **States:** text + icon + border for every state; never color alone; errors announced with a heading.
- **RTL:** column mirrors, step indicator flips, focus ring symmetrical.
- **Trade-off:** lowest density — more scrolling and clicks; power users will find it slow; needs a compact toggle eventually.

### 9 — Compact Pro

- **Shell:** tree nav 260 px (expandable Catalogue → Matières/Variantes/Opérations) + tabbed workspace (multiple open devis) + ribbon toolbar under the tabs (grouped actions: Fichier, Ligne, Document).
- **Quote editor:** classic grid with a ribbon above (Ajouter ligne, Dupliquer, Remise, Imprimer), formula bar for the active cell.
- **Data display:** dense tables, bold headers, grid lines, blue selection, status bar with sums.
- **Tokens:** light `bg #F3F4F6 · surface #FFFFFF · fg #101418 · muted #4E5862 · border #CDD3DA · primary #1F4E9C`; dark `bg #101317 · surface #181C22 · fg #E8ECF1 · border #2A3038 · primary #7FA9FF`.
- **Type:** Source Sans 3 + Noto Sans Arabic 13 px, uppercase section labels, strong weight contrast, tabular numerals.
- **Density/shape:** 34 px rows, 3 px radius, 1 px borders, subtle elevation on tabs.
- **States:** modal dialogs for warnings; toast for saved actions; red-tinted row for errors.
- **RTL:** tree right, ribbon groups mirror, tab order flips, icons mirrored where directional.
- **Trade-off:** heaviest composition (ribbon = tabs + toggle groups + dropdowns); visually dated; must avoid feeling like legacy software.

### 10 — RTL d'abord

- **Shell:** right-side nav (mirrors to the left in FR), header with prominent FR/AR toggle, editor column max-width 960 px + preview drawer that opens on demand.
- **Quote editor:** single column of lines with wide dims/qty fields, sticky total bar at the bottom, preview drawer for the PDF.
- **Data display:** calm tables, 1 px borders, generous leading, status as outline badges.
- **Tokens:** light `bg #FCFAF5 · surface #FFFFFF · fg #15181C · muted #575D66 · border #E3DED2 · primary #0B6E99`; dark `bg #121417 · surface #1A1D21 · fg #F0EEE9 · border #2C3138 · primary #6FC7E8`.
- **Type:** Inter for Latin UI + Noto Naskh Arabic for AR body, 15 px base, AR line-height 1.7 vs 1.5 Latin, tabular numerals.
- **Density/shape:** 42 px rows, 8 px radius, 1 px borders, elevation on drawer only.
- **States:** inline field errors; warning strip above the totals; "à vérifier" as an outline badge with a confirm action.
- **RTL:** RTL is the reference implementation; FR is the mirror; every spacing token is logical (`start/end`, never `left/right`).
- **Trade-off:** FR users get a right-side nav and an Arabic-first rhythm; requires double visual QA on every screen.

## Self-check

### Difference axes (rule: any two proposals differ on ≥ 3 of layout, density, theme, type, shape)

| # | Layout | Density | Theme | Type | Shape |
|---|---|---|---|---|---|
| 1 | L1 rail + top bar | D2 high | T1 warm paper / indigo | Y1 Plex Sans | S6 |
| 2 | L2 icon rail + palette | D2 high | T2 dark slate / amber | Y2 Inter + mono | S2 |
| 3 | L3 master-detail | D4 med-low | T3 paper / red | Y3 serif headings | S0 |
| 4 | L4 top nav + 3-pane | D3 medium | T4 cool grey / teal | Y4 Inter Tight + Kufi | S4 |
| 5 | L5 segmented tabs, no rail | D3 medium | T5 warm sand / green | Y5 Rubik | S10 |
| 6 | L6 full grid + status bar | D1 ultra-high | T6 white / blue | Y6 12–13 px tabular | S2 |
| 7 | L7 bento + sidebar | D3 medium | T7 lavender / violet | Y7 Tajawal | S16 |
| 8 | L8 single column | D5 low | T8 pure B/W / cyan | Y8 Noto 16 px | S8 |
| 9 | L9 tree + tabs + ribbon | D2 high | T9 grey chrome / blue | Y9 Source Sans 13 px | S3 |
| 10 | L10 right nav + drawer | D4 med-low | T10 ivory / sky blue | Y10 Naskh body | S8 |

- Layout, theme and type are unique per proposal, so every pair differs on at least those three axes; density and shape add further separation (no pair shares more than two identical axis values).
- No proposal is a color swap of another: shell, navigation model and editor pattern all change.

### Buildability

- All 10 use only shadcn/ui primitives installed by CLI (`button`, `input`, `table`, `tabs`, `card`, `badge`, `dialog`, `sheet`, `dropdown-menu`, `command`, `tooltip`, `separator`, `scroll-area`, `resizable`, `sonner`) — exact availability for Base UI is verified at M2-P4.1, not assumed.
- All differences are expressible as CSS variables (`--background`, `--foreground`, `--card`, `--primary`, `--muted-foreground`, `--border`, `--radius`, `--ring`) plus font files and layout composition outside `components/ui/`.
- Fonts are bundled WOFF2, OFL-licensed, with Arabic coverage: IBM Plex Sans Arabic, Noto Naskh Arabic, Noto Kufi Arabic, Noto Sans Arabic, Rubik, Tajawal. Licenses and subsetting are verified at M0-P2.2 before any font is committed.
- No proposal requires a UI library, icon set beyond shadcn's, animation library, or network access.

### Contrast rules applied to all 10

- Body text ≥ 4.5:1 minimum, ≥ 7:1 where stated; AAA proposals (5, 8, 10) target ≥ 7:1 body and ≥ 7:1 secondary.
- Borders and focus rings ≥ 3:1 against adjacent surfaces; focus always visible with a 2 px ring + offset.
- No state conveyed by color alone (icon + text + border).
- Every proposal defines light and dark token sets; measured ratios are recorded in `docs/dev/design.md` at lock, not asserted here.

### Out of scope (not built)

- No previews, no components, no fonts committed, no tokens applied. Previews: at most 3, on request, one task each.

## Previews (requested 2026-12-21; gate cap: 3, one task each)

User requested previews of #1, #3 and #8. Each is a separate task; the other 7 proposals stay text-only.

| # | Proposal | Task | Status |
|---|---|---|---|
| 1 | Atelier Clair | M0-P2.1a | built — `src/app/preview/atelier-clair/page.tsx`; dev URL `http://localhost:3000/preview/atelier-clair` (light/dark toggle in the bottom bar) |
| 3 | Cartouche | M0-P2.1b | built — `src/app/preview/cartouche/page.tsx`; dev URL `http://localhost:3000/preview/cartouche` (tabs: Aperçu / Calcul / Conditions / Historique; light/dark toggle in the bottom bar) |
| 8 | Contraste Max | M0-P2.1c | not built — user stopped previews and locked #1 |

**Outcome (2026-12-21):** user picked **#1 Atelier Clair**; locked in `docs/dev/design.md` at M0-P2.2. Preview artifacts (`src/app/preview/**`, `src/features/design-preview/**`) were removed at the lock. Previews were throwaway static mocks: fictional data, preview-scoped tokens, not wired to services.

Pick a number (mixing is allowed).
