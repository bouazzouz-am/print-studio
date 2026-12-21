# Design Lock — #1 Atelier Clair

- **Chosen:** #1 **Atelier Clair** (from `docs/dev/design-matrix.md`, proposal #1)
- **Locked:** 2026-12-21 (M0-P2.2)
- **User pick:** explicit pick of style #1 after previews #1 and #3; preview #8 was not built (user stopped previews at M0-P2.2).
- **Status:** binding UI contract. Changing the lock requires an explicit user request. Implementation of the shell/theme/fonts happens in the UI tasks (M2-P4.x); no Phase 3 UI work may contradict this file.

## Tokens (CSS variables)

Locked theme replaces the provisional shadcn `nova`/neutral theme in `src/app/globals.css` at the app-shell task (M2-P4.2): light values on `:root`, dark values on `.dark` (`@custom-variant dark (&:is(.dark *))` already present). Only CSS variables are used for theme; no hard-coded colors in components.

| Variable | Light | Dark |
| --- | --- | --- |
| `--background` | `#faf9f6` | `#14151a` |
| `--foreground` | `#17181c` | `#f2f1ec` |
| `--card` | `#ffffff` | `#1c1e25` |
| `--card-foreground` | `#17181c` | `#f2f1ec` |
| `--popover` | `#ffffff` | `#1c1e25` |
| `--popover-foreground` | `#17181c` | `#f2f1ec` |
| `--primary` | `#2b3a8f` | `#9aa8ff` |
| `--primary-foreground` | `#ffffff` | `#10121a` |
| `--secondary` | `#efede6` | `#262a33` |
| `--secondary-foreground` | `#17181c` | `#f2f1ec` |
| `--muted` | `#f1efe9` | `#22252c` |
| `--muted-foreground` | `#5b6070` | `#a8aebb` |
| `--accent` | `#edebf5` | `#262a3d` |
| `--accent-foreground` | `#2b3a8f` | `#c3cbff` |
| `--destructive` | `#b3261e` | `#ff8a80` |
| `--border` | `#85837b` | `#70747f` |
| `--input` | `#85837b` | `#70747f` |
| `--ring` | `#2b3a8f` | `#9aa8ff` |
| `--radius` | `0.375rem` (6 px) | `0.375rem` (6 px) |
| `--sidebar` | `#f4f2ec` | `#191b21` |
| `--sidebar-foreground` | `#17181c` | `#f2f1ec` |
| `--sidebar-primary` | `#2b3a8f` | `#9aa8ff` |
| `--sidebar-primary-foreground` | `#ffffff` | `#10121a` |
| `--sidebar-accent` | `#e7e4f0` | `#252a3a` |
| `--sidebar-accent-foreground` | `#2b3a8f` | `#c3cbff` |
| `--sidebar-border` | `#85837b` | `#70747f` |
| `--sidebar-ring` | `#2b3a8f` | `#9aa8ff` |

State tokens (locked additions; used by the stock-shortage banner and the "à vérifier" badge):

| Variable | Light | Dark |
| --- | --- | --- |
| `--warning-surface` | `#fffbeb` | `#281711` (amber-950 at 40 % over `--background`) |
| `--warning-border` | `#b45309` | `#f59e0b` |
| `--warning-foreground` | `#451a03` | `#fef3c7` |
| `--warning-muted` | `#78350f` | `#fde68a` |
| `--verify-text` | `#92400e` | `#fcd34d` |

Destructive text/icons use `--destructive`; error rows use `bg-destructive/5`. No state is conveyed by color alone: warning = icon + title + text + border; error = icon + text + tinted row; "à vérifier" = icon + text badge.

### Measured contrast (WCAG 2.x relative luminance, computed 2026-12-21)

Rules from `docs/dev/design-matrix.md`: body ≥ 7:1 (proposal #1), secondary text ≥ 4.5:1, borders/inputs/focus rings ≥ 3:1 against adjacent surfaces, all text/background pairs ≥ 4.5:1.

| Pair | Light | Dark | Min |
| --- | --- | --- | --- |
| `foreground` on `background` | 16.85 | 16.12 | 7 |
| `foreground` on `card` | 17.74 | 14.72 | 7 |
| `muted-foreground` on `background` | 5.95 | 8.19 | 4.5 |
| `muted-foreground` on `card` | 6.27 | 7.48 | 4.5 |
| `muted-foreground` on `muted` | 5.45 | 6.89 | 4.5 |
| `primary-foreground` on `primary` | 9.98 | 8.38 | 4.5 |
| `primary` on `background` | 9.48 | 8.18 | 4.5 |
| `primary` on `card` | 9.98 | 7.46 | 4.5 |
| `accent-foreground` on `accent` | 8.46 | 8.99 | 4.5 |
| `secondary-foreground` on `secondary` | 15.14 | 12.71 | 4.5 |
| `destructive` on `background` | 6.21 | 7.99 | 4.5 |
| `destructive` on `card` | 6.54 | 7.29 | 4.5 |
| `border` on `background` | 3.61 | 3.90 | 3 |
| `border` on `card` | 3.80 | 3.56 | 3 |
| `border` on `muted` | 3.30 | 3.28 | 3 |
| `border` on `sidebar` | 3.39 | 3.68 | 3 |
| `input` on `background` | 3.61 | 3.90 | 3 |
| `ring` on `background` | 9.48 | 8.18 | 3 |
| `ring` on `card` | 9.98 | 7.46 | 3 |
| `sidebar-foreground` on `sidebar` | 15.85 | 15.22 | 7 |
| `sidebar-accent-foreground` on `sidebar-accent` | 7.96 | 9.05 | 4.5 |
| `sidebar-primary` on `sidebar` | 8.91 | 7.72 | 4.5 |
| `warning-foreground` on `warning-surface` | 14.44 | 15.45 | 7 |
| `warning-muted` on `warning-surface` | 8.75 | 13.81 | 4.5 |
| `warning-border` on `background` | 4.77 | 8.49 | 3 |
| `verify-text` on `background` / `card` | 6.73 / 7.09 | 12.64 / 11.54 | 4.5 |

Focus style: 2 px ring (`--ring`) with 2 px offset, always visible on keyboard focus.

## Fonts

- **Latin UI:** IBM Plex Sans (SIL Open Font License 1.1, © 2017 IBM Corp., Reserved Font Name "Plex").
- **Arabic UI:** IBM Plex Sans Arabic (same license).
- **License verification (2026-12-21):** OFL 1.1 confirmed at `https://raw.githubusercontent.com/IBM/plex/master/LICENSE.txt`; bundling with the app is permitted, the license text must ship with the font files (reserved name "Plex" restricts modified versions only).
- **Delivery:** bundled local WOFF2 files loaded with `next/font/local` (Next.js 16.5.3 Font Optimization), `display: "swap"`, CSS variables `--font-sans` (Plex Sans) and `--font-sans-arabic` (Plex Sans Arabic); fallback stack `ui-sans-serif, system-ui, sans-serif`. No `next/font/google` and no network at build or runtime once fonts are committed (preview-only `next/font/google` was removed with the previews).
- **Weights:** 400 (regular), 500 (medium), 600 (semibold) for both families; Arabic includes Latin glyphs as fallback for mixed runs.
- **Subsetting:** Latin subset for IBM Plex Sans; Arabic + Latin subsets for IBM Plex Sans Arabic. Font files and the OFL license text are committed with the first UI task that wires them (M2-P4.2); license and subsetting are verified here before any font is committed.
- **Type scale:** 14 px base body, 1.25 ratio (12 / 14 / 16 / 18 / 20 / 24 px), headings use the same sans family (no serif), weight 600, tight tracking on large headings. Tabular numerals (`font-variant-numeric: tabular-nums`) for all amounts, quantities, percentages, dates and codes. Uppercase tracked micro-labels (11–12 px, `tracking-wide`) for section/column labels.
- **Font-scale setting:** user-adjustable font scale changes the root base size (14 px default) while spacing stays fixed; wired at the app-shell task (PRD §10).

## Radius, spacing, density

- **Radius:** 6 px base (`--radius: 0.375rem`); derived shadcn radii (`sm`/`md`/`lg`/`xl` = ×0.6/×0.8/×1/×1.4) stay from the theme mapping. Pills/avatars use `rounded-full`.
- **Borders:** 1 px, `--border`; hairline rules instead of cards/shadows. No elevation except sheets/dialogs (overlay shadow only).
- **Density:** high — 36 px table rows (table header 36 px; body rows ~36 px at `py-2`), 8/12 px cell/control padding, compact controls (`h-8` inputs, `h-9` nav buttons), 24 px main content padding.
- **Layout spacing:** 4 px base grid; section gaps 12–20 px.

## Layout shell

- **Left rail:** fixed sidebar, 232 px wide at ≥ 1280 px; collapses to a 64 px icon-only rail below 1280 px (automatic via breakpoint; manual collapse toggle at the app-shell task). Brand block 56 px (h-14) with 32 px "PS" monogram + product name + agency name. Nav groups (uppercase micro-labels): Pilotage (Tableau de bord), Ventes (Devis, Clients, Catalogue), Atelier (Stock, Production), Analyse (Rapports); footer: Réglages, separator, user block (avatar initials, name, role). Active item: `sidebar-accent` background + 2 px start-edge `primary` bar.
- **Top bar:** sticky, 56 px (h-14), `background/95` + backdrop blur, bottom border. Left: breadcrumb (section › current document number + status badge). Right: global search (256 px input with start icon, visible ≥ 1280 px), FR/AR segmented language toggle, separator, user menu (avatar initials, name, role, chevron).
- **Main content:** centered `max-w-[1200px]`, 24 px horizontal padding, 20 px top padding.
- **Quote editor:** full-width table, one row per line (Désignation, Dimensions, Qté, P.U., Total), inline stock warning banner above the table, "Ajouter une ligne" / "Appliquer une remise" actions under the table with keyboard hint ("Tab pour la ligne suivante · Entrée pour valider"), totals block pinned bottom-right (`max-w-sm` card): Sous-total, Remise, Total, then Gérant-only block: Coût de revient, Majoration sur coût + Arabic, Marge sur prix + Arabic. Catalog opens as a right sheet (feature task).
- **Minimum window:** 1280×800 design target; verified usable at 800 px wide with the icon rail (preview smoke).

## Component conventions

- shadcn/ui via CLI only (Base UI, `base-nova`, `rtl: true`); `src/components/ui/` never hand-edited; compose/wrap outside `ui/`. Installed primitives so far: `button`, `table`, `badge`, `input`, `separator`, `tabs` (see `docs/dev/components.md`).
- Theme only through the CSS variables above; variants and states composed with Tailwind utilities and `cn` from `@/lib/utils` (re-exporting `cn`).
- Logical properties only (`ps-`, `pe-`, `ms-`, `me-`, `start-`, `end-`, `border-s`, `border-e`, `text-start`, `text-end`) — no `left`/`right`/`pl-`/`pr-`.
- Icons: lucide-react, 16 px in buttons/rows (`size-4`), 14 px in inline hints; icon-only controls require `aria-label` or `title`.
- Status badges: `outline` variant; "à vérifier" uses warning tokens + icon + text.
- Tables: sticky header optional, hairline row dividers, hover highlight only (no zebra), numeric cells end-aligned and tabular.
- Buttons: `default` primary for main action (Envoyer le devis), `outline` secondary (Aperçu PDF), `ghost` tertiary.
- Markup vs margin labels are always distinct: **"Majoration sur coût" / "الزيادة على التكلفة"** and **"Marge sur prix" / "الهامش على السعر"**; below-floor price requires Gérant approval with reason (UI shows the flow; enforcement in Rust).
- Cost/margin fields are Gérant-only; Commercial/Opérateur payloads omit them in Rust — UI gating is never the control.
- Amounts: `12 500 DA` (decimals only when non-zero), `DD/MM/YYYY`, Western digits `0–9`.

## RTL rules

- FR is LTR default; AR is RTL via client-side locale provider (M0-P3.19) setting `<html lang dir>` and shadcn `DirectionProvider` (add `direction` component via CLI at that task). No locale route prefixes.
- Rail moves to the right (start side); nav icons/chevrons that are directional mirror; search field and its icon mirror; table column order mirrors via logical properties; totals block flips to the start side.
- Numerals, amounts, dates, codes stay LTR-isolated inside RTL text (bidi isolation, e.g. `dir="ltr"` / `<bdi>`), Arabic-normalized search (M0-P3.19).
- Mixed markup/margin labels show Arabic with `lang="ar" dir="rtl"`; Latin product codes in Arabic lines are isolated.
- Arabic line-height is slightly looser (1.6–1.7) than Latin (1.5); both use IBM Plex Sans Arabic/Plex Sans at the locked scale.

## Agreed changes vs preview #1

- **Borders strengthened** to meet the design-matrix rule "borders ≥ 3:1 against adjacent surfaces": light `--border`/`--input`/`--sidebar-border` `#e2e0d9` → `#85837b`; dark `#2e313b` → `#70747f`. All other color tokens are identical to the preview.
- **Warning/state tokens** made explicit (preview used Tailwind amber utilities directly): `--warning-surface`, `--warning-border`, `--warning-foreground`, `--warning-muted`, `--verify-text` as tabled above.
- **Rail breakpoint:** icon rail (64 px) below 1280 px, full 232 px rail at ≥ 1280 px (as implemented in the preview).
- **Preview artifacts removed:** `src/app/preview/**` and `src/features/design-preview/**` deleted at M0-P2.2 (throwaway Phase 2 mocks); preview #8 was not built.
- **Fonts:** preview used `next/font/google` (build-time network); locked design uses bundled local WOFF2 via `next/font/local` (no build-time network).
- **Theme application:** `src/app/globals.css` still holds the provisional `nova` theme until M2-P4.2 applies the locked tokens; the preview's `.atelier-clair` scoping is not carried over.

## Build constraints

- Static export only (`output: "export"`, no SSR/Server Actions/server route handlers); desktop Tauri window; offline runtime; no new UI library; all UI primitives from shadcn CLI; no hand-edited `components/ui/`.
- Contrast, fonts, logical properties and component rules above are checked at every UI task; violations are bugs.
