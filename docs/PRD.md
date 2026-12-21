# PRD — Local-First Estimation, Quoting & Stock Desktop App for Printing/Signage Agencies (Algeria)

|                    |                                                                                                                    |
| ------------------ | ------------------------------------------------------------------------------------------------------------------ |
| **Working name**   | TBD (placeholder: _Print Studio_)                                                                                  |
| **Version**        | 1.0 (locked)                                                                                                       |
| **Date**           | 2026-12-20                                                                                                         |
| **Stack**          | Rust + Tauri (backend), Next.js App Router static export (frontend), shadcn/ui, SQLite                             |
| **Primary market** | Printing, signage and advertising agencies in Algeria (وكالات طباعة واشهار)                                        |
| **Status**         | Locked. Decisions D1–D10 and all former open items approved (see §17.2); remaining items in §17.3 are non-blocking |

---

## 1. Vision & Problem

Algerian print and signage agencies price jobs from habit, Excel sheets and memory. Material is bought in rolls and sheets at fluctuating DZD prices, consumed as m², linear meters, pieces and ml, and wasted in ways nobody records. Estimates, stock and real consumption never connect, so margins are guessed.

**Vision:** an offline-first desktop app where an operator builds a trustworthy devis in minutes, the accepted devis becomes a job that deducts real stock, and the gérant can see estimated vs. actual cost and margin, with every number reproducible and auditable.

### 1.1 Goals

1. **Deterministic pricing:** identical inputs always produce identical prices (integer arithmetic, no floats in the money path).
2. **End-to-end flow:** calculate → devis → accepted → job (bon de commande) → stock deduction → delivery (bon de livraison) → payments/reste à payer.
3. **Trusted stock:** lot-based, FIFO, with estimated vs. actual consumption and waste reasons.
4. **Flexible catalog:** any service expressible as BOM + operations; no code change for new products.
5. **Local-first reliability:** works fully offline; survives power cuts; automatic backups; no lock-in (CSV export).
6. **Bilingual:** FR and AR (RTL) UI and documents, correct on any machine.
7. **Role-based visibility:** costs and margins hidden from roles that must not see them.

### 1.2 Non-Goals (v1)

- Full invoicing, TVA/timbre fiscal compliance, G50, e-invoicing, accounting, multi-invoice reconciliation (only an "invoiced externally" flag and light payment tracking).
- LAN/multi-PC concurrent use, cloud sync, mobile/web clients (the data model is sync-ready; no sync is built).
- Machine scheduling, Gantt planning, task assignment, notifications.
- Remnant (offcut) tracking per piece; full supplier module/purchase orders.
- Formula/scripting engine for pricing; custom roles; visual document-template designer; e-signature.
- Online catalog or live price feed; English UI; auto-update.
- Printer/RIP integration or reading machine ink counters.

---

## 2. Users & Roles

An agency typically has 3–8 people on 1–2 PCs. One installation = one agency = one database.

| Role                     | Typical person           | Purpose                                                                                 |
| ------------------------ | ------------------------ | --------------------------------------------------------------------------------------- |
| **Gérant/Admin**         | Owner/manager            | Everything: costs, margins, settings, users, catalog, backup/restore, approvals         |
| **Commercial**           | Sales/estimator          | Clients, devis, jobs overview, payments; sees prices, **not** purchase costs or margins |
| **Opérateur/Production** | Press/finishing operator | Job tickets, material usage, actual consumption and waste; sees **no prices**           |

### 2.1 Permission Matrix (enforced in Rust; see §5.4)

| Capability                                          |   Gérant    |  Commercial  |   Opérateur   |
| --------------------------------------------------- | :---------: | :----------: | :-----------: |
| Agency settings, users, backup/restore              |      ✔      |      –       |       –       |
| Catalog: view materials with costs                  |      ✔      |      –       |       –       |
| Catalog: view materials/services without costs      |      ✔      |      ✔       | ✔ (no prices) |
| Catalog: create/edit materials, services, templates |      ✔      |      –       |       –       |
| Pricing rules, client tiers, margin floor           |      ✔      |      –       |       –       |
| Clients: create/edit                                |      ✔      |      ✔       |       –       |
| Devis: create/edit/send/revise                      |      ✔      |      ✔       |       –       |
| Devis: view cost breakdown and margin               |      ✔      |      –       |       –       |
| Manual discount within limits                       |      ✔      |      ✔       |       –       |
| Discount/price below margin floor                   | ✔ (approve) | request only |       –       |
| Accept/refuse devis, create job                     |      ✔      |      ✔       |       –       |
| Job status: À faire → En production → Prêt          |      ✔      |      ✔       |       ✔       |
| Job status: Livré/Annulé, create deliveries         |      ✔      |      ✔       |       –       |
| Log actual consumption and waste                    |      ✔      |      –       |       ✔       |
| Payments (add/void with reason)                     |      ✔      |      ✔       |       –       |
| Stock: purchases, adjustments                       |      ✔      |      –       |       –       |
| Stock: view levels (no cost)                        |      ✔      |      ✔       |       ✔       |
| Reports: margin, valuation                          |      ✔      |      –       |       –       |
| Audit log view                                      |      ✔      |      –       |       –       |
| Export CSV (non-cost data)                          |      ✔      |      ✔       |       –       |

---

## 3. Product Scope Overview

Modules: **Setup & Settings · Catalog (Materials, Operations, Templates) · Pricing Rules · Clients · Devis · Jobs · Stock · Payments · Documents (PDF) · Import/Export · Backup · Audit · Dashboard.**

**Dashboard (Gérant/Commercial, minimal):** devis awaiting reply, jobs due soon/overdue, low-stock materials, outstanding _reste à payer_ (Gérant sees margin summary). _No charts requirement in v1._

---

## 4. Domain Rules & Conventions

### 4.1 Numeric Representation (normative)

| Quantity         | Representation                                                   | Notes                                                     |
| ---------------- | ---------------------------------------------------------------- | --------------------------------------------------------- |
| Money            | `i64` **centimes** (1 DA = 100)                                  | Displayed as `12 500 DA`; decimals shown only if non-zero |
| Percent / rates  | `i32` **basis points** (1% = 100 bp)                             | e.g. 35% = 3500                                           |
| Dimensions       | `i64` **millimetres**                                            |                                                           |
| Quantities       | `i64` **milli-units** of the material's base unit                | 1.250 m² = 1250                                           |
| Unit cost        | `i64` **milli-centimes per base unit** (`mc`)                    | 1 centime/unit = 1000 mc; enables sub-centime precision   |
| Cost of quantity | `centimes = round_half_up(qty_milli × unit_cost_mc / 1_000_000)` | Intermediate math in `i128`                               |

- **Rounding:** every division rounds **half up** (away from zero for positives) to the stated target precision. Negative values (credits/adjustments) use half away from zero.
- Floats are **forbidden** in `core` for money, quantity and percent math (lint-enforced).
- **Area:** `area_milli_m2 = ceil(width_mm × height_mm × qty / 1000)` (1 milli-m² = 1000 mm²).
- **Dates:** stored as UTC ISO-8601 timestamps; displayed `DD/MM/YYYY` in local time. Digits are Western `0–9` in all locales.

### 4.2 Units

Base units: `m2`, `m`, `piece`, `sheet`, `ml`, `l`, `kg`, `hour`. Each material has a **base unit** (consumed by jobs) and a **purchase unit** with a conversion factor (e.g. roll of 50 m → 50 000 milli-m; bottle 1 l → 1000 ml).

### 4.3 Identifiers & Sync-Readiness

All records: `id` (UUID v7), `created_at`, `updated_at`, `created_by`, `deleted_at` (soft delete). Human document numbers are separate (§9.2).

---

## 5. Architecture

### 5.1 Layers

```
Next.js (static export, shadcn/ui, client-side i18n provider)
        │  typed Tauri commands (generated TS types)
Tauri command layer (thin: auth context, DTO mapping per role)
        │
core crate (pure Rust: costing, pricing, stock/FIFO, numbering, permissions, audit rules)
        │
db layer (SQLite WAL, forward-only migrations, repositories, transactions)
```

- **`core`** has no Tauri/UI/DB dependency; fully unit- and property-tested; golden-file test vectors (§7.9).
- **Next.js** is a static export bundled in the app; **no Node runtime/sidecar and no local HTTP port**.
- **Typed bindings** auto-generated from Rust types so UI/Rust cannot drift.

### 5.2 Persistence

- SQLite, **WAL mode**, `foreign_keys=ON`, `synchronous=FULL` for the primary DB.
- Every state-changing operation (accept devis, consume stock, issue document, record payment) runs in **one transaction**.
- **Migrations:** forward-only, versioned, run at startup; an **automatic pre-migration backup** is made first; on failure the app restores it and shows a clear error.

### 5.3 Backup & Restore

- Automatic local backup: on app close (throttled), before every migration, and on a configurable schedule (default daily, keep last 14, configurable folder).
- Manual single-file **export** (`.pdbak`: DB snapshot + issued PDFs + manifest + checksum); optional password encryption.
- **Restore** validates checksum and schema version, shows the backup's date and counts, and requires Gérant confirmation. If the backup is **older** than the current data, a stronger warning is shown.
- **Number safety after restore:** numbering sequences persist a high-water mark in a small sidecar file; on restore the app sets `next = max(restored, sidecar)` to avoid reusing issued numbers (and warns if gaps appear).

### 5.4 Security

- Argon2id password hashing (parameters tuned to ≥250 ms on a low-end PC); local PIN-style quick-unlock is **not** in v1.
- Gérant **recovery code** generated at setup (shown once, must be confirmed); lost password + lost code = documented restore-from-backup path only.
- **Authorization is in Rust.** Role-specific DTOs: for Commercial/Opérateur, cost/margin fields are **absent** from responses, not merely hidden in the UI.
- Auto-lock after configurable idle time; manual "switch user".
- DB is not encrypted at rest in v1 (documented risk); backups can be encrypted.
- Tauri allowlist minimal: no shell, no arbitrary FS, no network. CSP strict. Fonts and assets bundled.

### 5.5 Platform

- **Primary:** Windows 10+ (WebView2). Linux/macOS best-effort. Minimum hardware target: 4 GB RAM, dual-core CPU, HDD acceptable.
- Installer ≤ 40 MB (target). Manual updates via installer; settings and data live in the user data directory and survive upgrades.

### 5.6 Non-Functional Targets

_Hardware-dependent figures are **provisional** and must be validated on real agency PCs during the pilot (M5); the targets may be revised from measurements._

| Area                   | Target                                                                            |
| ---------------------- | --------------------------------------------------------------------------------- |
| Cold start to login    | ≤ 3 s on target hardware                                                          |
| Line price calculation | ≤ 50 ms; full devis (20 lines) ≤ 200 ms                                           |
| Catalog                | 5 000 materials/services searchable with ≤ 150 ms response                        |
| Data volume            | 50 000 devis, 200 000 stock movements without UX degradation                      |
| Crash safety           | No data loss beyond the last committed transaction on power cut                   |
| Offline                | 100% of features offline                                                          |
| Accessibility          | Keyboard-first operation for devis entry; min 14 px base font; high-contrast mode |

---

## 6. Data Model

_(Types: `id`=UUID, `c`=centimes, `mc`=milli-centimes, `m`=milli-units, `bp`=basis points, `mm`=millimetres. All tables carry the common columns of §4.3 unless stated.)_

### 6.1 Core Tables

| Table                          | Key columns                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `agency_settings` (single row) | name, logo_blob, address, wilaya, phones, email, `rc`, `nif`, `nis`, `ai`, default_doc_language (`fr`/`ar`/`fr_ar`), default_margin_bp, rounding_step_c (5000/10000), min_job_charge_c, margin_floor_bp, quote_validity_days, price_entry_mode (`ht`/`ttc`), show_tva_info (bool, default false), tva_rate_bp (default 1900), block_unverified_prices (bool, default true), payment_terms_text, doc_footer_text, backup_folder, backup_retention |
| `users`                        | username, display_name, role (`gerant`/`commercial`/`operateur`), password_hash, ui_language, is_active, last_login_at, recovery_hash (Gérant)                                                                                                                                                                                                                                                                                                   |
| `clients`                      | type (`particulier`/`entreprise`/`administration`/`revendeur`), name, phone, whatsapp, email, address, wilaya, `rc`, `nif`, `nis`, `ai`, notes, tier_id → `client_tiers`                                                                                                                                                                                                                                                                         |
| `client_tiers`                 | code, name_fr, name_ar, adjustment_kind (`discount_bp`/`margin_override_bp`), adjustment_bp                                                                                                                                                                                                                                                                                                                                                      |
| `materials`                    | name_fr, name_ar, category_id, base_unit, purchase_unit, purchase_to_base_factor_m, track_stock (bool), low_stock_threshold_m, last_purchase_cost_mc, notes, is_example (bool), needs_verification (bool)                                                                                                                                                                                                                                        |
| `material_variants`            | material*id, label (e.g. "1.6 m"), roll_width_mm (nullable), sheet_w_mm, sheet_h_mm (nullable), last_purchase_cost_mc, sku. \_Stock and cost are per variant.*                                                                                                                                                                                                                                                                                   |
| `categories`                   | name_fr, name_ar, parent_id, default_margin_bp (nullable)                                                                                                                                                                                                                                                                                                                                                                                        |
| `operations`                   | name_fr, name_ar, unit (`m2`/`m`/`piece`/`hour`), rate_c (per unit), min_charge_c, is_machine (bool), notes                                                                                                                                                                                                                                                                                                                                      |
| `product_templates`            | name_fr, name_ar, category_id, pricing_unit (`m2`/`m`/`piece_sheet`/`fixed_hour`/`kit`), default_waste_bp, default_setup_c, is_example                                                                                                                                                                                                                                                                                                           |
| `template_materials`           | template_id, material_id, variant_id (nullable → chosen at quote time), consumption_rule (see §7.3), params (JSON: margins, gaps, setup waste, sides)                                                                                                                                                                                                                                                                                            |
| `template_operations`          | template_id, operation_id, units_rule (e.g. `printed_area`, `per_piece`, `perimeter`, `fixed:n`), params                                                                                                                                                                                                                                                                                                                                         |
| `template_kit_items`           | template_id, child_template_id, qty_rule — for composite kits                                                                                                                                                                                                                                                                                                                                                                                    |
| `pricing_rules`                | scope_kind (`all`/`category`/`material`/`template`/`client_tier`), scope_id, step (`margin`/`volume_tier`/`client_adjust`/`min_charge`), params JSON, priority, is_active                                                                                                                                                                                                                                                                        |
| `volume_tiers`                 | rule_id, from_qty_m (inclusive), to_qty_m (exclusive/nullable), mode (`unit_price_c`/`margin_bp`), value                                                                                                                                                                                                                                                                                                                                         |

### 6.2 Stock

| Table             | Key columns                                                                                                                                                                              |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `purchases`       | purchase_date, supplier_name (free text, optional), note, total_c                                                                                                                        |
| `purchase_lines`  | purchase_id, variant_id, qty_purchase_unit_m, unit_cost_c_per_purchase_unit → derives `unit_cost_mc` per base unit                                                                       |
| `stock_lots`      | variant_id, source (`purchase`/`opening`/`adjustment`), received_at, initial_qty_m, remaining_qty_m, unit_cost_mc                                                                        |
| `stock_movements` | lot_id, variant_id, kind (`purchase`/`opening`/`consume_estimated`/`consume_actual`/`waste`/`adjust`/`reversal`), qty_m (signed), cost_c, job_id (nullable), reason, user_id, created_at |

Invariant: `remaining_qty_m = initial_qty_m + Σ movements(lot)` and may go negative only on the designated **negative-stock lot** (see §7.6).

### 6.3 Commercial Documents

| Table                 | Key columns                                                                                                                                                                                                                                                                    |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `quotes`              | number (`DEV-YYYY-NNNN`), client_id, status (`brouillon`/`envoye`/`accepte`/`refuse`/`expire`), current_revision, valid_until, language                                                                                                                                        |
| `quote_revisions`     | quote_id, revision_no, created_by, subtotal_c, discount_kind/value, job_min_applied (bool), total_c, cost_total_c, margin_bp, note — **immutable once status ≥ envoye**                                                                                                        |
| `quote_lines`         | revision_id, position, template_id (nullable), description_fr/ar, pricing_unit, dims_mm (w,h), qty_m, params JSON (inputs), `breakdown` JSON (**full calculation snapshot**), cost_c, price_before_round_c, final_c, price_override_c (nullable), override_reason, override_by |
| `jobs`                | number (`BC-YYYY-NNNN`), quote_revision_id, client_id, status (`a_faire`/`en_production`/`pret`/`livre`/`annule`), priority (`normal`/`urgent`), due_date, invoiced_externally (bool), invoice_ref (text, optional)                                                            |
| `job_consumption`     | job_id, quote_line_id, variant_id, estimated_qty_m, actual_qty_m (nullable), waste_qty_m, reason, logged_by                                                                                                                                                                    |
| `deliveries`          | job_id, number (`BL-YYYY-NNNN`), delivered_at, note, received_by_name                                                                                                                                                                                                          |
| `delivery_lines`      | delivery_id, quote_line_id, qty_m                                                                                                                                                                                                                                              |
| `payments`            | job_id, amount_c, paid_at, method (`especes`/`virement`/`cheque`/`ccp`/`baridimob`/`autre`), note, voided_at, void_reason                                                                                                                                                      |
| `documents`           | kind (`devis`/`bc`/`bl`), number, revision_no, language, template_code, source_id, pdf_blob_or_path, sha256, snapshot_json, issued_at, issued_by                                                                                                                               |
| `numbering_sequences` | kind, year, last_number                                                                                                                                                                                                                                                        |
| `audit_log`           | seq, at, user_id, action, entity, entity_id, before_json, after_json, reason, `prev_hash`, `hash` (SHA-256 chain: tamper-evident)                                                                                                                                              |
| `import_batches`      | kind, filename, row_counts, status, report_json                                                                                                                                                                                                                                |
| `schema_migrations`   | version, applied_at, checksum                                                                                                                                                                                                                                                  |

### 6.4 Key Constraints

- Quote revisions with status ≥ `envoye` are immutable; edits create a new revision.
- A job references the **accepted revision**; later revisions require explicit "apply revision to job".
- `payments.amount_c > 0`; voiding keeps the row.
- Documents are write-once; reprint reads the stored PDF.

---

## 7. Calculation Specification (normative)

All steps use §4.1 arithmetic. Every line stores its inputs and every intermediate value in `breakdown` JSON.

### 7.1 Pipeline per quote line

```
C_materials  = Σ material costs (7.3, 7.4)
C_operations = Σ operation costs (7.5)
C_line       = C_materials + C_operations                     (step 1: base cost)
P1  = markup(C_line, margin_bp)                               (step 2)
P2  = apply volume tier(P1 or unit price, qty)                (step 3)
P3  = apply client-tier adjustment(P2)                        (step 4)
P4  = apply manual discount(P3)                               (step 5)
P5  = max(P4, line_min_charge)                                (step 6)
P_final = round_to_step(P5, rounding_step)                    (step 7)
```

- **Step 2:** `P1 = round_half_up(C_line × (10000 + margin_bp) / 10000)`. Margin source precedence: _specific scope wins_ (material/template > category > all); equal specificity → higher `priority`; still tied → lowest rule id (deterministic).
- **Step 3 (volume tier):** the band containing the line's quantity applies. Mode `unit_price_c`: `P2 = unit_price_c × qty_in_pricing_unit` (replaces P1); mode `margin_bp`: recompute `P2 = markup(C_line, tier.margin_bp)`.
- **Step 4 (client tier):** `discount_bp`: `P3 = round_half_up(P2 × (10000 − d) / 10000)`; `margin_override_bp`: `P3 = markup(C_line, override)` if a stricter (lower) price than P2, otherwise P2 (documented; tier cannot raise price).
- **Step 5 (manual discount):** percent `P4 = round_half_up(P3 × (10000 − d)/10000)` or fixed `P4 = P3 − fixed_c` (never below 0). Reason text required when discount > 0.
- **Step 6:** `line_min_charge` from rule/template/settings (largest applicable).
- **Step 7:** `round_to_step(x, s) = round_half_up(x / s) × s` with `s ∈ {5000, 10000}` centimes (50/100 DA); `s` is per-agency, optional "none".
- **Price override:** operator may set `price_override_c`; it replaces `P_final`, requires a reason, is audited, and is **also checked against the margin floor** (§7.8).

### 7.2 Job-level totals

```
subtotal_c   = Σ P_final(line)                     (lines rounded individually, then summed)
after_disc_c = subtotal_c − doc_discount_c          (fixed or % of subtotal; reason required)
total_c      = round_to_step(max(after_disc_c, job_min_charge_c), s)
reste_c      = total_c − Σ payments(not voided)
```

`job_min_applied` is recorded when the minimum changes the total. Rounding per line and then summing is intentional; the sum of the printed line totals therefore always equals the printed subtotal.

### 7.3 Roll materials (m², m) — waste & offcut rule

Inputs: piece `w×h` mm, `qty`, variant `roll_width_mm = R`, `side_margin_mm = m` (each side), `gap_mm = g`, `setup_waste_mm = S`, `waste_bp = W`.

- Printable width `P = R − 2m`.
- For each orientation (not rotated: across=`w`, along=`h`; rotated: across=`h`, along=`w`) with `across ≤ P`:
  - `n_across = floor((P + g) / (across + g))`
  - `rows = ceil(qty / n_across)`
  - `L = rows × along + (rows − 1) × g + S`
- Choose orientation with smallest `L`; tie → **not rotated**. If neither fits: error `PIECE_TOO_WIDE` (UI proposes wider variant or tiling).
- `L_billed = ceil(L × (10000 + W) / 10000)`.
- **Consumption** (m): `L_billed` in milli-m. **Cost** = `cost(L_billed, variant.last_purchase_cost_mc)`.
- Policy `full_width` (default for flexible media) charges full consumed length × roll width; `exact_area` (optional per template) charges only piece area plus `W`. The chosen policy is stored in the breakdown.

### 7.4 Sheet materials

- **Rigid boards (forex/dibond/plexi), fractional use:** `area_needed = piece area × qty`; `consumption = ceil(area_needed × (10000 + W)/10000)` in milli-m² of sheet area; cost from per-m² cost derived from sheet price ÷ sheet area. Optional policy `whole_sheets` rounds up to full sheets for brittle/expensive materials.
- **Digital print sheets with imposition (flyers, cartes):** sheet `S_w×S_h`, margins `m`, gap `g`:
  - `n_a = floor((S_w − 2m + g)/(p_w + g))`, `n_d = floor((S_h − 2m + g)/(p_h + g))`, per_sheet = `n_a × n_d`; try rotated piece; take max; tie → not rotated.
  - `sheets_base = ceil(qty / per_sheet)`; `sheets_total = ceil(sheets_base × (10000 + W)/10000) + setup_sheets`.
  - Double-sided printing: print operation units × 2 (material sheets unchanged).

### 7.5 Operations

`op_cost = max(round_half_up(units × rate_c), op_min_charge_c)` where units by rule: `printed_area` (milli-m², × sides), `per_piece`, `perimeter_m`, `length_m`, `hours`, `fixed`. Machine hourly rates are plain operations (`is_machine`).

- Consumables sold per ml (ink): either modeled as a material consumed by `ml_per_m2 × printed_area` or folded into the print operation rate (agency choice; starter catalog uses the latter).

### 7.6 Stock — FIFO

- Stock is deducted at **job start** (`À faire → En production`, default and decision Q4). The app creates `consume_estimated` movements consuming lots **oldest `received_at` first** (tie: lot id). An optional agency setting can move the deduction to _job completion_, but the default is job start. Actual consumption is reconciled afterwards by the adjustment below.
- A consumption spanning lots creates one movement per lot; `cost_c` per movement uses that lot's `unit_cost_mc`.
- If stock is insufficient, the remainder is taken from an auto-created **negative lot** at the variant's last purchase cost, a warning is shown, and the next purchase **reconciles** the negative lot first.
- **Actual consumption:** operator logs `actual_qty_m` and `waste_qty_m` (+ reason from list or free text). The app posts a `consume_actual`/`waste` delta movement = `actual − estimated` (can be positive or negative). Variance (est vs. actual cost) is stored on the job.
- **Cancelled job:** estimated movements are reversed **except** quantities already logged as actual/waste, which remain.
- `track_stock=false` materials never create lots/movements; cost still enters the estimate.

### 7.7 Estimated vs. actual margin (Gérant only)

`estimated_margin_bp = floor((total_c − C_est) × 10000 / total_c)`;
`actual_margin_bp` uses FIFO lot costs of actual + waste movements plus operation costs. Both shown on the job.

### 7.8 Margin floor

`effective_margin_bp = floor((P_final − C_line) × 10000 / P_final)` (margin **on price**; step 2 uses markup **on cost**). The UI must label them distinctly everywhere they appear ("Majoration sur coût" / "Marge sur prix", and their Arabic equivalents) to prevent confusion. If below `margin_floor_bp`, the line is flagged; only a Gérant can approve (approval recorded with user/time/reason). A Commercial can _request_ approval; the devis stays in `brouillon` until approved.

### 7.9 Worked Example & Golden Vectors (required test vectors)

**Vector V1 — Bâche banner.** Piece 3000×1000 mm, qty 2. Variant: roll R = 1600 mm, side margin 20 mm, gap 20 mm, setup 0, waste 0 bp. Last purchase cost: 500 DA/m (= 50 000 centimes/m = 50 000 000 mc/m). Print op: 150 DA/m². Finish: 40 DA/piece. Margin 35% (3500 bp). Client tier Entreprise (0). Manual discount 5% (500 bp). Min charge 2 000 DA. Rounding 50 DA (5000 c).

| Step              | Computation                                                                     | Result                   |
| ----------------- | ------------------------------------------------------------------------------- | ------------------------ |
| Printable width   | 1600 − 40                                                                       | 1560 mm                  |
| Orientation       | across = 1000 (3000 > 1560 → rotated N/A); n_across = ⌊(1560+20)/(1000+20)⌋ = 1 | rows = 2                 |
| Length            | 2×3000 + 1×20                                                                   | 6020 mm                  |
| Material cost     | 6020 × 50 000 000 / 1 000 000                                                   | 301 000 c (3 010 DA)     |
| Print op          | printed area 6.000 m² × 15 000 c                                                | 90 000 c (900 DA)        |
| Finishing         | 2 × 4 000 c                                                                     | 8 000 c (80 DA)          |
| **C_line**        |                                                                                 | **399 000 c (3 990 DA)** |
| P1 (×1.35)        | 399 000 × 13 500 / 10 000                                                       | 538 650 c                |
| P4 (−5%)          | 538 650 × 9 500 / 10 000 = 511 717.5 → half up                                  | 511 718 c                |
| P5 (min 2 000 DA) | max(511 718, 200 000)                                                           | 511 718 c                |
| **P_final**       | round to 5 000: 511 718/5 000 = 102.34 → 102 × 5 000                            | **510 000 c (5 100 DA)** |
| Effective margin  | ⌊(510 000 − 399 000) × 10 000 / 510 000⌋                                        | 2176 bp (21.76%)         |
| Payments          | deposit 2 000 DA → reste                                                        | 3 100 DA                 |

**Vector V2 — FIFO.** Lot A: 10.000 m @ 480 DA/m; Lot B: 50.000 m @ 500 DA/m. Consume 12.000 m → 10.000 from A (480 000 c) + 2.000 from B (100 000 c) = **580 000 c**. Estimate at last purchase cost = 600 000 c → variance **−20 000 c**.

**Vector V3 — Imposition.** Card 90×50 mm on SRA3 (320×450 mm), margin 5 mm, gap 2 mm: n_a = ⌊(320−10+2)/(90+2)⌋ = 3, n_d = ⌊(450−10+2)/(50+2)⌋ = 8 → 24/sheet; rotated: ⌊(312)/(52)⌋=6 × ⌊442/92⌋=4 = 24 → tie → not rotated. Qty 1000 → 42 sheets base; waste 3% → ⌈43.26⌉ = 44; setup 2 → **46 sheets**.

Property tests: monotonicity (more qty never lowers total unless tier says so), idempotent recalculation, rounding invariants, `Σ lot movements = remaining`.

---

## 8. Feature Requirements & User Stories

Priorities: **P0** = must for v1, **P1** = should, **P2** = nice.

### 8.1 Setup & Onboarding (Epic E1)

- **E1-S1 (P0)** As a Gérant, I run a first-launch wizard to create the agency in ~10 minutes: (1) Gérant account + recovery code, (2) identity & logo + RC/NIF/NIS/AI, (3) defaults (language, margin, rounding 50/100, minimum charge), (4) catalog: starter / import / empty, (5) optional opening stock, (6) guided first devis with sample client.
- **E1-S2 (P0)** As a Gérant, I load an **editable starter catalog** (bâche, vinyl, forex, dibond, flyers, cartes de visite, enseigne simple) with placeholder prices flagged **"à vérifier"** until I confirm each.
- **E1-S3 (P0)** I can import materials, clients, opening stock from CSV/Excel with a **validation preview**.
- **E1-S4 (P1)** I can enable demo data and wipe it in one click.

### 8.2 Catalog (E2)

- **E2-S1 (P0)** Create materials with FR/AR names, base/purchase units, conversion, variants (roll widths, sheet sizes), track-stock flag, low-stock threshold.
- **E2-S2 (P0)** Create operations (print, cut, laminate, install, design, transport) with rate, unit, minimum.
- **E2-S3 (P0)** Build product templates (BOM + operations + waste/setup defaults + pricing unit) and kits.
- **E2-S4 (P1)** Duplicate/archive items; archived items stay in old devis.

### 8.3 Pricing (E3)

- **E3-S1 (P0)** Configure margin rules by scope; volume tiers; client tiers; minimum charges; rounding; margin floor.
- **E3-S2 (P0)** Every line shows a calculation breakdown (Gérant: with costs; Commercial: price steps only).
- **E3-S3 (P0)** Final-price override with reason; audited; floor-checked.

### 8.4 Clients (E4)

- **E4-S1 (P0)** Create/edit clients (phone/WhatsApp-first) with type/tier and fiscal IDs; soft delete only.
- **E4-S2 (P0)** Duplicate-phone warning; merge is **not** in v1.
- **E4-S3 (P1)** Client page: devis, jobs, payments, outstanding balance.

### 8.5 Devis (E5)

- **E5-S1 (P0)** Create a devis: pick client, add lines from templates (choose variant, dimensions, qty, options), live price.
- **E5-S2 (P0)** Statuses Brouillon → Envoyé → Accepté/Refusé/Expiré; automatic Expiré after `valid_until`.
- **E5-S3 (P0)** Revise a sent devis → new revision (`-R2`), old one retained read-only, differences viewable.
- **E5-S4 (P0)** Issue PDF devis (FR/AR/bilingual).
- **E5-S5 (P0)** Stock availability warning on acceptance (warn, never block).
- **E5-S6 (P1)** Duplicate a devis as a starting point for a new one.

### 8.6 Jobs & Production (E6)

- **E6-S1 (P0)** Accepting a devis creates a job (BC number) linked to the accepted revision; PDF bon de commande.
- **E6-S2 (P0)** Job pipeline À faire → En production → Prêt → Livré (Annulé at any time before Livré); each change logged.
- **E6-S3 (P0)** Due date, priority flag; list sorted by due date; filters by status/client.
- **E6-S4 (P0)** Operator logs actual consumption and waste with a reason.
- **E6-S5 (P0)** Partial deliveries; each generates a BL; job is `Livré` when all quantities delivered.
- **E6-S6 (P1)** Applying a new revision to a job in production shows a diff and requires confirmation.

### 8.7 Stock (E7)

- **E7-S1 (P0)** Record purchases (date, optional supplier text, qty, unit cost) → lots; updates last purchase cost.
- **E7-S2 (P0)** Manual adjustments (count, damage) with reason; movement history per variant.
- **E7-S3 (P0)** Low-stock list; stock level views (no cost for non-Gérant).
- **E7-S4 (P1)** Stock valuation report (Gérant).

### 8.8 Payments (E8)

- **E8-S1 (P0)** Add payment entries (amount, date, method, note); `reste à payer` auto-calculated; void with reason.
- **E8-S2 (P0)** Deposit and balance appear on BC/BL; "paid in full" indicator.
- **E8-S3 (P0)** `invoiced externally` flag + optional invoice reference text.

### 8.9 Documents (E9)

- **E9-S1 (P0)** Devis, BC, BL PDFs from 2 built-in templates + B&W mode; header from settings; cachet/signature area; amount in words (FR/AR); validity and payment terms.
- **E9-S2 (P0)** Numbering per type/year, gap-free, never reused; revision suffix.
- **E9-S3 (P0)** Reprint returns the stored PDF (hash verified); "Save as…" with filename `DEV-2026-0042_ClientName.pdf`.

### 8.10 Backup, Import/Export, Audit (E10)

- **E10-S1 (P0)** Automatic + manual backup; restore with safeguards.
- **E10-S2 (P0)** CSV export for catalog, clients, stock, devis list, payments.
- **E10-S3 (P0)** Audit log viewer (Gérant): filter by user/entity/date; chain verification button.

---

## 9. Documents (PDF) Specification

### 9.1 Engine

Rust-native PDF generation with **bundled fonts** (Arabic Naskh/Cairo-class + Latin sans), explicit text shaping, RTL table support, mixed-direction runs. _Library selection requires a spike (§17-Q3) with an Arabic correctness test set before commitment._

### 9.2 Numbering

`DEV-YYYY-NNNN`, `BC-YYYY-NNNN`, `BL-YYYY-NNNN`; 4+ digits; counters per kind per year; assigned at **issue** time inside the same transaction as the document row (gap-free); drafts show "BROUILLON" with no number.

### 9.3 Content

Header (logo, agency, address, phone, RC/NIF/NIS/AI), client block (with fiscal IDs if present), document number/date/revision, validity (devis), line table (description, qty, unit, unit price, total), job total, amount in words, deposit received, reste à payer (BC/BL), payment terms, cachet/signature box, footer text. Documents never show costs or margins. When `show_tva_info` is enabled, an **informational** HT / TVA / TTC block is added (see §9.5).

### 9.4 Languages

`fr`, `ar`, or bilingual (AR above FR per block). Descriptions use `name_ar`/`name_fr`; missing translation falls back to the other language and flags the line in the preview.

### 9.5 Optional Informational Tax Lines (decision Q1)

- Off by default. Settings: `price_entry_mode` (prices entered as HT or TTC), `show_tva_info`, `tva_rate_bp` (default 1 900 bp = 19%).
- If enabled, the document shows HT, TVA amount and TTC computed from the job total with half-up rounding to the centime; the block is labelled informational and is **not** a fiscal invoice.
- Timbre fiscal, per-line TVA rates, TVA reporting and G50 remain non-goals. The wording of the block and the legal mentions must be reviewed by a local accountant before release.

---

## 10. Internationalization & Localization

- UI: FR and AR (RTL), chosen **per user**; layout mirrors in RTL (tables, icons, navigation).
- Client-side i18n provider (no locale route prefixes, compatible with static export); translation catalogs are bundled.
- Western digits `0–9` everywhere; `DD/MM/YYYY`; money `12 500 DA`.
- Search normalizes Arabic: strips diacritics, unifies alef/ya/ta marbuta forms; FR search is accent-insensitive.
- User-entered mixed-direction text uses Unicode bidi isolation.

---

## 11. Import / Export

- **Formats:** CSV (UTF-8 and Windows-1256 detected with user override) and XLSX (first sheet). Arabic or French headers mapped via a column-mapping screen (saved per import kind).
- **Number parsing:** accepts `12500`, `12 500`, `12.500,50`, `12,500.50`, and a trailing/leading `DA`/`د.ج`; ambiguous cases prompt the user once per file.
- **Preview:** shows valid / warning / error rows; nothing is written until the user confirms; errors downloadable as CSV; the batch is atomic or "skip invalid rows" (user choice).
- **Duplicates:** materials matched by normalized name + variant; policy options _skip / update / create new_.
- **Opening stock without cost:** default to the material's last purchase cost, else require a cost; never silently zero.
- **Export:** catalog, clients, stock levels/lots (Gérant), devis list, payments, audit log; UTF-8 with BOM for Excel compatibility.

---

## 12. UX Requirements

- shadcn/ui components; **keyboard-first devis entry** (add line, Tab through dimensions/qty, live total).
- Persistent role-aware navigation; Opérateur sees a simplified "Mes travaux" board.
- Clear states for: warnings (stock shortage, below floor), errors (piece too wide), and "à vérifier" prices.
- Light/dark themes; font scale setting; no required internet anywhere.
- Destructive actions (void payment, cancel job, restore backup) require confirmation and reason where relevant.

---

## 13. Acceptance Criteria (selected, testable)

**AC-1 Determinism.** _Given_ vector V1 inputs, _when_ the line is calculated 1 000 times on any supported OS, _then_ `P_final = 510 000 c` and every breakdown value equals §7.9 exactly.

**AC-2 No floats.** _Given_ the `core` crate, _when_ CI runs the lint, _then_ no `f32/f64` appears in money/qty/percent code paths.

**AC-3 Role visibility.** _Given_ a Commercial session, _when_ any command returning a devis/material is called, _then_ the payload contains no purchase cost, margin or breakdown cost fields (verified by serialization tests, not UI checks).

**AC-4 Immutability.** _Given_ a devis with status `envoye`, _when_ a user edits a line, _then_ the app creates revision R2, keeps R1 byte-identical, and the issued R1 PDF hash is unchanged.

**AC-5 FIFO.** _Given_ vector V2, _when_ 12 m are consumed, _then_ two movements are created (10 000 and 2 000 milli-m) with costs 480 000 c and 100 000 c, and lot remaining quantities are 0 and 48 000.

**AC-6 Actual vs. estimated.** _Given_ a job with estimated 12.000 m, _when_ the operator logs actual 13.500 m with reason "reprint", _then_ a +1.500 m movement is created, stock decreases accordingly, and job variance shows the cost difference (Gérant only).

**AC-7 Cancelled job.** _Given_ a job in production with logged waste, _when_ it is cancelled, _then_ estimated movements are reversed except logged actual/waste quantities.

**AC-8 Negative stock.** _Given_ insufficient stock, _when_ a job starts, _then_ it proceeds with a visible warning, consumption goes to the negative lot, and a later purchase reconciles it before creating positive stock.

**AC-9 Margin floor.** _Given_ floor 1 500 bp, _when_ a Commercial applies a discount giving 1 200 bp, _then_ the line is flagged, the devis cannot be sent, and a Gérant approval (with reason) unblocks it and is audited.

**AC-10 Payments.** _Given_ total 5 100 DA and a payment of 2 000 DA, _then_ reste = 3 100 DA; voiding the payment restores reste = 5 100 DA and keeps the voided row with reason.

**AC-11 Numbering.** _Given_ concurrent issue attempts and a restore from an older backup, _then_ no issued number is ever reused and gaps (if any) are reported.

**AC-12 Crash safety.** _Given_ a forced process kill during "accept devis", _then_ on restart either the full operation (job + movements + number) exists or none of it does.

**AC-13 Migration safety.** _Given_ a migration failure, _then_ the app restores the automatic pre-migration backup, starts on the previous schema and shows an actionable error.

**AC-14 Arabic documents.** _Given_ an Arabic client name with a Latin product code (e.g. "Dibond 3mm"), _then_ the PDF renders correct shaping, bidi order and RTL table layout on a machine without Arabic fonts installed.

**AC-15 Import.** _Given_ a Windows-1256 CSV with `12.500,50 DA` prices, _then_ the preview parses them as 1 250 050 c, flags ambiguous rows, and nothing is written before confirmation.

**AC-16 Audit.** _Given_ any price override, stock adjustment, status change, or settings change, _then_ an audit row with user, before/after and reason exists and the hash-chain verification passes; editing a row externally makes verification fail.

**AC-17 Performance.** _Given_ the target low-end PC and a 5 000-item catalog, _then_ search ≤ 150 ms and a 20-line devis recalculates ≤ 200 ms.

---

## 14. Edge Cases Register (must be covered by tests or explicit UX)

| #   | Case                                            | Required behavior                                                                               |
| --- | ----------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| 1   | Piece wider than every roll variant             | Error `PIECE_TOO_WIDE`, suggest wider roll or tiling (split into panels with overlap parameter) |
| 2   | Same material, different roll widths            | Separate variants with own cost/stock                                                           |
| 3   | Price edited after lots consumed                | Past movements keep their lot cost; only last-purchase cost for future estimates changes        |
| 4   | Devis edited after acceptance                   | New revision; job keeps old revision until explicitly applied                                   |
| 5   | Verbal acceptance, paperwork later              | Status can be set to Accepté with date backfilled and note                                      |
| 6   | Administration paying months later              | Payment entries remain open; outstanding list sorted by age                                     |
| 7   | Quantity spanning two lots at different costs   | One movement per lot (AC-5)                                                                     |
| 8   | Operator forgot a purchase → negative stock     | Allowed with warning; reconciled on purchase                                                    |
| 9   | Discount below cost                             | Flag + Gérant approval (AC-9)                                                                   |
| 10  | Rounding per line vs total                      | Per line, then summed; documented                                                               |
| 11  | Inks bought in liters, consumed per m²          | Material in ml with per-m² consumption, or folded into print rate                               |
| 12  | Cheap consumables                               | `track_stock=false`; cost still estimated                                                       |
| 13  | Deleted/archived catalog item used in old devis | Old devis unaffected (snapshot)                                                                 |
| 14  | Two users editing same devis                    | Single-PC; last-save wins is **forbidden** — optimistic version check blocks stale save         |
| 15  | Staff leaves                                    | Account disabled, history preserved                                                             |
| 16  | Forgotten Gérant password                       | Recovery code; else restore path documented                                                     |
| 17  | Power cut mid-operation                         | Transaction atomicity (AC-12)                                                                   |
| 18  | Restore older backup                            | Warning + numbering protection (AC-11)                                                          |
| 19  | Huge/odd logo file                              | Resized and re-encoded at upload, size limit enforced                                           |
| 20  | Windows 7/8.1                                   | Unsupported; installer detects and explains                                                     |
| 21  | Partial delivery then change request            | Delivered quantities locked; remainder follows new revision                                     |
| 22  | Currency formatting copy/paste                  | Parser accepts common DZ formats (§11)                                                          |

---

## 15. Testing & Quality Strategy

- **Unit/property tests** for all `core` functions; **golden vectors** V1–V3 plus a growing corpus from real agency devis (anonymized) as regression fixtures.
- **Migration tests:** every migration tested upgrading from every prior schema using fixture databases.
- **Permission tests:** serialization-level assertions per role.
- **PDF tests:** golden-image comparison on FR/AR/bilingual sample documents on Windows (CI) with fonts bundled.
- **E2E (Tauri + Playwright):** first-run wizard, devis → job → delivery → payment, backup/restore.
- **Soak/crash tests:** randomized kill-during-write on the DB layer.

---

## 16. Release Plan

| Milestone                | Content                                                                                                                                                       |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **M0 — Spikes (2–3 wk)** | PDF engine selection + Arabic shaping (decision Q3); Tauri/static-export/i18n proof; SQLite migrations & backup harness; core crate skeleton with V1–V3 tests |
| **M1 — Engine**          | Catalog, templates, pricing pipeline, stock/FIFO, audit chain (headless, fully tested)                                                                        |
| **M2 — Quoting**         | Clients, devis lifecycle, revisions, PDFs, numbering                                                                                                          |
| **M3 — Production**      | Jobs, consumption/waste, deliveries, payments, dashboard                                                                                                      |
| **M4 — Setup & Safety**  | Wizard, starter catalog, import/export, backup/restore, roles hardening                                                                                       |
| **M5 — Pilot**           | 2–3 real agencies; parallel run with their Excel; validate starter-catalog prices (Q5) and hardware targets (§5.6); fix list                                  |
| **v1.0**                 | Windows installer, French/Arabic user guide, backup guide                                                                                                     |

**Success metrics (pilot):** first devis within 30 min of install; ≥ 90% of pilot devis priced within ±3% of the agency's manual price once the catalog is verified; zero data-loss incidents; ≥ 70% of jobs with logged actual consumption after 4 weeks.

---

## 17. Risks & Open Questions

### 17.1 Risks

| Risk                                          | Mitigation                                                                                |
| --------------------------------------------- | ----------------------------------------------------------------------------------------- |
| Arabic PDF correctness                        | M0 spike with fixed test corpus; fall back to pre-shaped glyph runs if needed             |
| Operators skip logging actual consumption     | Default estimated deduction; one-tap "as estimated"; show waste report to Gérant          |
| Placeholder starter prices mistaken as real   | "à vérifier" badge blocks sending a devis until confirmed (configurable)                  |
| Fiscal expectations (TVA/timbre) on documents | Out of scope; legal mentions configurable; see Q1                                         |
| Single-PC data loss (disk failure)            | Auto backups + prompt to copy backups to USB/other drive; backup-age warning on dashboard |
| Windows 10+ WebView2 absence on old PCs       | Installer bootstraps WebView2 runtime offline-capable bundle                              |

### 17.2 Resolved Decisions (formerly open questions)

| #   | Decision                                                                                                                                       |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Q1  | **Tax display:** optional informational HT/TVA/TTC lines, **off by default**; no timbre fiscal; wording reviewed by a local accountant (§9.5). |
| Q3  | **PDF library:** chosen after the M0 Arabic-rendering spike against a fixed test corpus (AC-14); no commitment before the spike passes.        |
| Q4  | **Consumption timing:** stock deducted at **job start**, followed by the actual-consumption adjustment (§7.6).                                 |
| Q5  | **Starter catalog prices:** treated as placeholders flagged "à vérifier" and **validated with 2–3 real agencies** before v1.0 (M5).            |
| —   | **Audit log:** hash-chained, tamper-evident (approved).                                                                                        |
| —   | **Dashboard:** minimal (approved).                                                                                                             |
| —   | **"à vérifier" blocking:** configurable, default on (approved).                                                                                |
| —   | **Hardware performance targets:** provisional until measured on real PCs (§5.6).                                                               |
| —   | **UI labels:** cost markup and price margin always labelled distinctly (§7.8).                                                                 |

### 17.3 Items Still To Be Decided (non-blocking for build start)

- **Q2** — Product name, brand and installer identity.
- **Q6** — Licensing/distribution model (one-time license, per-installation key, trial); affects installer and settings, not core scope.
- **Q7** — Optional DB encryption-at-rest: **planned for v1.1** (not in v1.0).

---

## 18. Glossary

**Devis** quotation · **Bon de commande (BC)** order confirmation/job ticket · **Bon de livraison (BL)** delivery note · **Avance** deposit · **Reste à payer** outstanding balance · **Bâche/Flex** PVC banner · **Forex/Dibond/Plexi** rigid boards · **Enseigne** sign · **Caisson lumineux** lightbox · **Chute** offcut · **RC/NIF/NIS/AI** Algerian commercial/fiscal identifiers · **DA/DZD** Algerian dinar · **FIFO** first-in-first-out · **bp** basis point.
