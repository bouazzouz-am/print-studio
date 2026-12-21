# Project Milestones & Task Plan

- **Source of truth:** `docs/PRD.md` (v1.0, locked).
- **Execution contract:** `.agents/skills/tauri-nextjs-shadcn-architect/SKILL.md` (MUST/NEVER rules).
- **Layout planned from PRD §5.1 + skill §5:** Rust workspace with `core/` (pure: no Tauri/UI/DB), `db/` (SQLite/migrations/repositories), `src-tauri/src/{commands,services,models,errors}`; frontend `src/app/`, `src/components/ui/` (CLI-owned), `src/components/`, `src/features/<name>/`, `src/lib/`.
- **How this plan is executed:** every turn reads `docs/dev/PROGRESS.md`; execute exactly one task card then stop and report. Only the current phase is detailed in `PROGRESS.md`. Full atomic cards (Responsibility / Read / Create-Change / Depends on / Official docs / shadcn components / Out of scope / Done when / Checks / Docs to update / Status) are in `docs/tasks/`: [M0](tasks/M0-spikes.md) · [M1](tasks/M1-engine.md) · [M2](tasks/M2-quoting.md) · [M3](tasks/M3-production.md) · [M4](tasks/M4-setup-safety.md) · [M5](tasks/M5-pilot.md) · [v1.0](tasks/v1.0-release.md). Task IDs use `M<milestone>-P<phase>.<n>` where phase is the skill pipeline: **P1 Setup → P2 Design gate → P3 Logic → P4 Integration → P5 Verification → P6 Handoff**.
- **Hard gates:** no Phase 3 implementation before the design in `docs/dev/design.md` is locked by the user (M0-P2.2); no dependency without an ADR; no check skipped or disabled; docs updated on every task.

## Milestone Map

| ID   | Name           | Theme                                        | Primary PRD refs                        |
| ---- | -------------- | -------------------------------------------- | --------------------------------------- |
| M0   | Spikes         | Prove risky foundations before committing    | §5, §9.1, §15, §17.2 Q3                 |
| M1   | Engine         | Headless costing, stock, audit core          | §4, §6, §7, AC-1–2, AC-5, AC-16         |
| M2   | Quoting        | Clients, devis lifecycle, revisions, PDFs    | §6.3, §7.1–7.2, §8.4–8.5, §9, §10, AC-4, AC-9, AC-11, AC-14 |
| M3   | Production     | Jobs, consumption, deliveries, payments      | §7.6–7.7, §8.6–8.8, AC-6–8, AC-10, AC-12 |
| M4   | Setup & Safety | Onboarding, import/export, backup, hardening | §5.2–5.4, §8.1, §8.10, §11, AC-3, AC-13, AC-15 |
| M5   | Pilot          | Real-agency validation and hardening         | §5.6, §16, §17.1                        |
| v1.0 | Release        | Windows installer and user documentation     | §5.5, §16                               |

---

# M0 — Spikes (2–3 weeks)

**Objective:** de-risk foundations before committing to architecture choices.
**Exit criteria:** PDF/Arabic go-no-go with golden output; verified check pipeline; V1–V3 tests passing; migration backup/restore harness proven; locked design before any Phase 3 work.
**Task cards:** [M0-spikes.md](tasks/M0-spikes.md)

### Phase 1 — Setup

| ID      | Task | Responsibility | Depends on | PRD / AC |
| ------- | ---- | -------------- | ---------- | -------- |
| M0-P1.1 | Create `docs/dev/PROGRESS.md` | Initialize phase, task table, blockers, next task | — | skill §0/§6 |
| M0-P1.2 | Record installed toolchain versions and official docs URLs in `docs/dev/references.md` | Verify versions, then record docs checked for those versions | P1.1 | skill §2 |
| M0-P1.3 | Write ADR-001 for SQLite data-access/migration library | Compare viable options with `references/adr.md`, choose before install | P1.2 | §5.2, skill §3 |
| M0-P1.4 | Write ADR-002 for typed Rust→TS bindings generator | Compare viable generators, choose before install | P1.2 | §5.1, skill §3 |
| M0-P1.5 | Scaffold Next.js App Router frontend with official scaffolder | Generate frontend skeleton only | P1.1 | skill §1/§6 |
| M0-P1.6 | Scaffold Tauri app with official CLI and point `frontendDist` to `../out` | Generate Tauri shell wired to frontend output | P1.5 | §5.1 |
| M0-P1.7 | Configure Next.js static export | Set `output: 'export'` and remove server-only features | P1.6 | §5.1, skill §1 |
| M0-P1.8 | Create Rust workspace skeleton (`core`, `db`, `src-tauri` modules) | Create pure core, db, and command/service/model/error module layout | P1.6 | §5.1, skill §5 |
| M0-P1.9 | Initialize shadcn/ui via CLI and configure MCP server | Install theme setup, verify MCP, record components in `docs/dev/components.md` | P1.7 | skill §1 |
| M0-P1.10 | Configure frontend scripts for typecheck, lint, build, test | Add scripts/configs and record verified commands in `docs/dev/workflows.md` | P1.9 | skill §7 |
| M0-P1.11 | Configure Rust workspace fmt, clippy `-D warnings`, test commands | Add config/scripts and record commands in `docs/dev/workflows.md` | P1.8 | skill §7 |
| M0-P1.12 | Add Windows CI workflow running all configured checks | Run typecheck, lint, tests, builds, Rust checks on push/PR | P1.10, P1.11 | §15 |
| M0-P1.13 | Write initial `docs/dev/architecture.md` | Document layer boundaries, workspace crates, IPC/binding contracts | P1.8 | skill §9 |

### Phase 2 — Design gate (blocks all Phase 3 work)

| ID      | Task | Responsibility | Depends on | PRD / AC |
| ------- | ---- | -------------- | ---------- | -------- |
| M0-P2.1 | Draft 10 distinct design proposals in `docs/dev/design-matrix.md` and STOP | Text-only matrix meeting difference/contrast rules; ask user to pick a number | P1.7, P1.9 | skill §7.2 |
| M0-P2.2 | Lock chosen design in `docs/dev/design.md` after user picks a number | Record tokens (light/dark), fonts, radius, spacing, shell, component conventions, RTL rules | P2.1 + explicit user pick | skill §7.2 |

### Phase 3 — Logic / spike proofs (only after M0-P2.2)

| ID      | Task | Responsibility | Depends on | PRD / AC |
| ------- | ---- | -------------- | ---------- | -------- |
| M0-P3.1 | Define core numeric newtypes | Centimes, basis points, millimetres, milli-units, milli-centimes with checked arithmetic | P2.2, P1.8 | §4.1 |
| M0-P3.2 | Implement integer rounding helpers in core | Half-up, negative half-away-from-zero, ceil helpers with unit tests | P3.1 | §4.1 |
| M0-P3.3 | Add no-float enforcement for `core` | CI/lint check failing on `f32`/`f64` in money/quantity/percent paths | P3.1, P1.11 | AC-2 |
| M0-P3.4 | Implement roll-material consumption calculation | Orientation choice (tie = not rotated), gaps, setup, waste, `PIECE_TOO_WIDE` | P3.2 | §7.3 |
| M0-P3.5 | Implement operation cost calculation and printed-area helper | Units × rate with min charge and sides support | P3.2 | §7.5 |
| M0-P3.6 | Implement pricing pipeline steps 1–7 and margin-floor calculation | Pure functions yielding `P_final`, effective margin, and full breakdown values | P3.2, P3.5 | §7.1, §7.8 |
| M0-P3.7 | Implement sheet imposition calculation | Orientation max, gap/margin fit, tie = not rotated | P3.2 | §7.4 |
| M0-P3.8 | Implement FIFO lot consumption function in core | Oldest `received_at` first, tie lot id, one movement per lot crossed | P3.1 | §7.6 |
| M0-P3.9 | Add V1 golden-vector regression test | 1000-run determinism, exact breakdown, `P_final = 510 000 c`, margin 2176 bp | P3.4–P3.6 | §7.9, AC-1 |
| M0-P3.10 | Add V2 FIFO golden-vector test | 12 m spans lots: 10 000 + 2 000 milli-m, 480 000 c + 100 000 c | P3.8 | §7.9, AC-5 |
| M0-P3.11 | Add V3 imposition golden-vector test | 1000 cards → 42 base sheets, 3% waste, setup 2 → 46 sheets | P3.7 | §7.9 |
| M0-P3.12 | Implement SQLite connection factory with required PRAGMAs | WAL, `foreign_keys=ON`, `synchronous=FULL`, with tests | P1.3, P2.2 | §5.2 |
| M0-P3.13 | Implement forward-only migration runner | Versioned migrations, `schema_migrations` checksums, startup support | P3.12 | §5.2 |
| M0-P3.14 | Implement local pre-migration snapshot backup/restore helper | Snapshot DB, restore snapshot on demand, checksum/error handling | P3.13 | §5.2, AC-13 |
| M0-P3.15 | Add migration-failure restore test | Simulated failure restores snapshot and starts on previous schema | P3.14 | AC-13 |
| M0-P3.16 | Create fixed Arabic/FR/bilingual PDF test corpus fixtures | Arabic client names + Latin product codes, RTL tables, amounts | P2.2 | AC-14, §15 |
| M0-P3.17 | Run PDF candidate spike against corpus | Evaluate shaping, bidi, RTL tables, bundled fonts on machines without Arabic fonts; capture evidence | P3.16 | §9.1, AC-14 |
| M0-P3.18 | Write ADR-003 selecting the PDF engine | Comparison table + decision only if spike passes AC-14; record fallback | P3.17 | §17.2 Q3, skill §3 |
| M0-P3.19 | Build client-side i18n proof | FR/AR provider, per-user, RTL switching, bundled catalogs, no locale route prefixes | P2.2 | §10 |
| M0-P3.20 | Configure typed bindings generator and generate one sample command's types | Prove Rust→TS type generation end-to-end with a sample command | P1.4, P1.8 | §5.1 |
| M0-P3.21 | Add minimal Tauri capability allowlist and strict CSP proof | No shell, no arbitrary FS, no network; bundled assets | P1.6 | §5.4 |
| M0-P3.22 | Update `docs/dev/workflows.md` with verified M0 commands | Setup, scaffold, dev, build, test, check, generate-bindings commands | P3.20 | skill §9 |

### Phase 5 — Verification

| ID      | Task | Responsibility | Depends on | PRD / AC |
| ------- | ---- | -------------- | ---------- | -------- |
| M0-P5.1 | Run M0 verification gate | Clean checks, static export build, Tauri dev smoke, V1–V3, migration restore, Arabic PDF result recorded | all M0 | skill §7.5 |

---

# M1 — Engine

**Objective:** deliver the headless, fully tested domain engine with no UI dependency.
**Exit criteria:** engine headless with passing unit/property/golden/migration tests; FIFO/invariants proven; audit chain detects tampering; AC-1, AC-2, AC-5, AC-16 verified.
**Task cards:** [M1-engine.md](tasks/M1-engine.md)

| ID       | Task | Responsibility | Depends on | PRD / AC |
| -------- | ---- | -------------- | ---------- | -------- |
| M1-P3.1  | Create initial schema migration | All §6 tables, constraints, indexes, common columns, optimistic-lock version fields | M0-P3.13 | §6, §14 edge 14 |
| M1-P3.2  | Implement `agency_settings` repository and model | Single-row settings read/write matching §6.1 fields | P3.1 | §6.1 |
| M1-P3.3  | Implement users repository | CRUD, disable, lookup, preserve history | P3.1 | §6.1 |
| M1-P3.4  | Implement auth service | Argon2id hash/verify, recovery-code verify, session context | P3.3 | §5.4 |
| M1-P3.5  | Implement permission matrix and role guards in core | Capability matrix §2.1 enforced in Rust helpers | P3.1 | §2.1, AC-3 |
| M1-P3.6  | Implement catalog repositories | Categories, materials, variants, operations with soft delete | P3.1 | §6.1 |
| M1-P3.7  | Implement template repositories | `product_templates`, `template_materials`, `template_operations`, `template_kit_items` | P3.1 | §6.1 |
| M1-P3.8  | Implement pricing repositories | `client_tiers`, `pricing_rules`, `volume_tiers` | P3.1 | §6.1 |
| M1-P3.9  | Implement stock repositories | Purchases, lines, lots, movements within transactions | P3.1 | §6.2 |
| M1-P3.10 | Implement audit repository and hash-chained audit service | Append with `prev_hash`/`hash` SHA-256, verify chain, detect tamper | P3.1 | §6.3, AC-16 |
| M1-P3.11 | Implement numbering service | Per kind/year sequences, issue-time assignment, sidecar high-water mark, restore `max`, gap warning | P3.1 | §9.2, AC-11 |
| M1-P3.12 | Implement typed serializable domain errors | Error enum/module for `PIECE_TOO_WIDE` and all domain errors | P3.1 | §7.3 |
| M1-P3.13 | Implement purchase-unit→base-unit conversion and `unit_cost_mc` derivation | Roll/bottle/etc. conversion factors and unit-cost math | P3.6 | §4.2, §6.2 |
| M1-P3.14 | Implement material costing service policies | Roll `full_width`/`exact_area`, rigid fractional/`whole_sheets`, digital sheets, double-sided units | P3.13, M0-P3.4/7 | §7.3–7.4 |
| M1-P3.15 | Implement operation cost rules | `printed_area`, `per_piece`, `perimeter_m`, `length_m`, `hours`, `fixed`, min charges, machine ops | P3.12, M0-P3.5 | §7.5 |
| M1-P3.16 | Implement template BOM resolver | Resolve material rules/params/variant choices and operation unit rules into line inputs | P3.6, P3.7, P3.14, P3.15 | §6.1, §8.2 |
| M1-P3.17 | Implement kit expansion | Expand `template_kit_items` with `qty_rule` into child templates | P3.16 | §6.1 |
| M1-P3.18 | Implement pricing rule resolver | Scope specificity > priority > lowest rule id; resolve margin, volume, client, min-charge steps | P3.8 | §7.1 |
| M1-P3.19 | Implement quote-line pricing service | Combine BOM, costs, rules, overrides, and pure pipeline into full breakdown snapshot | P3.16, P3.18 | §7.1 |
| M1-P3.20 | Implement discount/override validation service | Reason requirements, fixed/percent limits, floor check, audit hook | P3.19, P3.10 | §7.1, §7.8 |
| M1-P3.21 | Implement job-level totals calculation | Rounded line sum, doc discount, job minimum, rounding step, `job_min_applied`, `reste_c` | M0-P3.6 | §7.2 |
| M1-P3.22 | Implement FIFO consumption service | Multi-lot movements, negative-stock lot creation at last cost, `track_stock=false` skip | P3.9, M0-P3.8 | §7.6, AC-5, AC-8 |
| M1-P3.23 | Implement purchase receipt service | Create lot, update last purchase cost, reconcile negative lot first | P3.22 | §7.6, AC-8 |
| M1-P3.24 | Implement stock adjustment service | Count/damage adjustments with reason and movement history query | P3.9 | §8.7 |
| M1-P3.25 | Implement actual/waste delta service and job variance storage | `consume_actual`/`waste` delta movements and variance cost | P3.22 | §7.6, AC-6 |
| M1-P3.26 | Implement job cancellation reversal service | Reverse estimated movements, keep logged actual/waste | P3.25 | §7.6, AC-7 |
| M1-P3.27 | Implement estimated vs actual margin service | Estimated margin bp and actual margin bp from lot costs + ops; Gérant-only mapping basis | P3.21, P3.25 | §7.7 |
| M1-P3.28 | Define role-specific DTO mapping with serde omission tests | Cost/margin fields absent for Commercial/Opérateur payloads | P3.5 | AC-3 |
| M1-P3.29 | Add property-based engine tests | Monotonicity, idempotent recalculation, rounding invariants, `Σ movements = remaining` | P3.19–P3.27 | §7.9, §15 |
| M1-P3.30 | Add migration fixture tests | Fresh DB → v1 schema checks and repository CRUD smoke | P3.1 | §15 |
| M1-P5.1  | Run M1 verification gate | Cargo fmt/clippy/test, AC-1/2/5/16, property tests, no-float check | all M1 | skill §7.5 |

---

# M2 — Quoting

**Objective:** complete client-to-issued-devis flow with revisions, PDFs, numbering, role-aware UI.
**Exit criteria:** devis create → send → revise → accept works; sent revisions and issued PDFs immutable; Arabic/bilingual PDF golden images pass; numbering protected; Commercial payloads contain no costs/margins.
**Task cards:** [M2-quoting.md](tasks/M2-quoting.md)

### Phase 3 — Logic

| ID       | Task | Responsibility | Depends on | PRD / AC |
| -------- | ---- | -------------- | ---------- | -------- |
| M2-P3.1  | Implement clients repository | Soft-delete, duplicate-phone lookup, tier reference, fiscal IDs | M1-P3.1 | §6.1, §8.4 |
| M2-P3.2  | Implement clients service and typed commands | Create/edit/list/search with duplicate-phone warning and role-aware DTOs | P3.1 | §8.4 |
| M2-P3.3  | Implement quote repository | Quotes, revisions, lines, optimistic version check, immutability guard | M1-P3.1 | §6.3, AC-4, edge 14 |
| M2-P3.4  | Implement quote creation/edit service | Template lines, live recalculation, breakdown snapshots, stale-save blocking | P3.3, M1-P3.19 | §8.5, edge 14 |
| M2-P3.5  | Implement quote status workflow | Brouillon/Envoyé/Accepté/Refusé/Expiré, expiry sweep, backfilled acceptance note/date | P3.3, M1-P3.10 | §8.5, edge 5 |
| M2-P3.6  | Implement quote revision service | New `-R2` revision copy, old read-only, difference model | P3.3, P3.5 | §8.5, AC-4 |
| M2-P3.7  | Implement margin-floor approval workflow service | Commercial request, Gérant approval with user/time/reason, send stays blocked until approved | P3.5, M1-P3.20 | §7.8, AC-9 |
| M2-P3.8  | Implement quote duplication service (P1) | Duplicate devis as new draft starting point | P3.4 | §8.5 E5-S6 |
| M2-P3.9  | Implement write-once document store | Store PDF blob/path, sha256, integrity verification, never overwrite | M1-P3.1 | §6.4, §9 |
| M2-P3.10 | Implement devis PDF rendering | 2 built-in templates, B&W mode, FR/AR/bilingual, settings header/footer, client block, line table, total, cachet/signature | M0-P3.18, M1-P3.2 | §9.3–9.4 |
| M2-P3.11 | Implement amount-in-words converter | FR and AR number-to-words for document totals | P3.10 | §9.3 |
| M2-P3.12 | Implement optional informational HT/TVA/TTC block | Off by default, `tva_rate_bp`, half-up centime rounding, informational label | P3.10 | §9.5, Q1 |
| M2-P3.13 | Implement missing-translation fallback flagging | Fallback FR/AR description and flag line in preview model | P3.10 | §9.4 |
| M2-P3.14 | Implement devis issue transaction and reprint | DEV-YYYY-NNNN + PDF + document row + snapshot in one txn; reprint stored PDF with verified hash | P3.9, P3.10, M1-P3.11 | §9.2, AC-4, AC-11 |
| M2-P3.15 | Implement client-side i18n provider and FR/AR catalogs | Per-user language, bundled catalogs, no locale prefixes | M0-P3.19 | §10 |
| M2-P3.16 | Implement locale formatting and search utilities | Money `12 500 DA`, `DD/MM/YYYY`, Western digits, Arabic normalization, FR accent-insensitive search | P3.15 | §10 |
| M2-P3.17 | Implement catalog management service and commands | Role-guarded CRUD/archive for categories, materials/variants, operations, templates/kits | M1-P3.6, M1-P3.7, M2-P3.2 | §2.1, §8.2 |

### Phase 4 — Integration (shadcn components searched/installed via MCP+CLI only)

| ID       | Task | Responsibility | Depends on | PRD / AC |
| -------- | ---- | -------------- | ---------- | -------- |
| M2-P4.1  | Install required shadcn primitives and record in `components.md` | Search/install needed components via MCP/CLI without hand-editing `components/ui/` | P3.15, M0-P1.9 | skill §1 |
| M2-P4.2  | Build app shell with role-aware navigation | Shell per locked design, light/dark, font scale, RTL mirroring, current user/role | P4.1, M0-P2.2, M1-P3.4 | §12, §10 |
| M2-P4.3  | Build login screen | Credential login wired to auth service via hook→service→adapter | M1-P3.4, P4.2 | §5.4 |
| M2-P4.4  | Build clients list/search and create/edit form | Duplicate-phone warning, loading/empty/error states, role-appropriate actions | P3.2, P4.1 | §8.4 |
| M2-P4.5  | Build pricing rules admin UI | Scopes, steps, priority, volume tiers, min charges, client tiers | M1-P3.8, P4.1 | §8.3 |
| M2-P4.6  | Build quote list page | Filters/search by status/client, role-appropriate actions | P3.3, P4.1 | §8.5 |
| M2-P4.7  | Build keyboard-first quote editor | Add line, Tab through dimensions/qty, variant choice, live totals, discounts, override reason | P3.4, P3.16, P4.1 | §8.5, §12 |
| M2-P4.8  | Build quote line breakdown view | Gérant sees costs; Commercial sees price steps only; distinct markup/margin labels FR/AR | P3.4, M2-P3.19 | §7.8, §8.3 |
| M2-P4.9  | Build margin-floor approval UI | Flags, Commercial request, Gérant approve/deny with reason | P3.7, P4.1 | AC-9 |
| M2-P4.10 | Build quote revision diff and revision actions | Show differences, trigger revision/duplicate, read-only old revisions | P3.6, P3.8 | §8.5 |
| M2-P4.11 | Build PDF issue/preview dialog | Language/template/B&W selectors, missing-translation warnings, Save as, reprint stored PDF | P3.10, P3.14 | §8.5, §9 |
| M2-P4.12 | Build catalog management UI (materials, variants, operations) | Gérant screens for materials/variants, categories, operations | P3.17, P4.1 | §8.2 |
| M2-P4.13 | Build product template and kit builder UI | Gérant screen to compose template BOM/operations and kit children | P3.17, P4.12 | §8.2 E2-S3 |

### Phase 5 — Verification

| ID      | Task | Responsibility | Depends on | PRD / AC |
| ------- | ---- | -------------- | ---------- | -------- |
| M2-P5.1 | Add quote-flow E2E smoke and PDF golden-image tests | FR/AR/bilingual golden images on Windows CI with bundled fonts | M2-P4.11 | §15, AC-14 |
| M2-P5.2 | Run M2 verification gate | Clean checks, AC-4 immutability, AC-9, AC-11 issue-time, role serialization tests | all M2 | skill §7.5 |

---

# M3 — Production

**Objective:** accepted devis → job → stock deduction → deliveries → payments, with dashboard and reports.
**Exit criteria:** atomic accept-devis flow (AC-12), FIFO/actual-vs-estimated/cancellation/negative-stock/payments tests passing, operator UI shows no prices.
**Task cards:** [M3-production.md](tasks/M3-production.md)

### Phase 3 — Logic

| ID       | Task | Responsibility | Depends on | PRD / AC |
| -------- | ---- | -------------- | ---------- | -------- |
| M3-P3.1  | Implement accept-devis transaction | Create job, assign BC number, link accepted revision, return stock warning; one txn | M2-P3.5, M1-P3.11 | §8.6, AC-12 |
| M3-P3.2  | Implement job status pipeline service | Role-gated transitions, audit each change, cancel before Livré, due date/priority/list queries | P3.1 | §8.6 |
| M3-P3.3  | Implement apply-revision-to-job service | Diff, explicit confirmation, delivered quantities locked, remainder follows new revision | P3.1, M2-P3.6 | §6.4, edge 21 |
| M3-P3.4  | Implement job-start stock deduction | `consume_estimated`, FIFO, negative-lot warning, `track_stock` skip, timing setting support | P3.2, M1-P3.22 | §7.6, AC-8 |
| M3-P3.5  | Implement operator actual/waste logging service | `actual_qty_m`/`waste_qty_m`, reasons, delta movements, one-tap "as estimated", variance storage | P3.4, M1-P3.25 | §7.6, AC-6 |
| M3-P3.6  | Wire cancellation reversal into job status | Reverse estimated movements while keeping logged actual/waste | P3.2, M1-P3.26 | AC-7 |
| M3-P3.7  | Implement delivery service | Partial deliveries, BL number in txn, `delivery_lines`, delivered-qty lock, auto-Livré when complete | P3.1, M1-P3.11 | §8.6, edge 21 |
| M3-P3.8  | Implement payments service | Add payment, void with reason keeping row, reste calculation, paid-in-full, external invoice flag/ref | P3.1, M1-P3.21 | §8.8, AC-10 |
| M3-P3.9  | Implement job estimated/actual margin and variance queries | Gérant-only margin data from actual/waste lot costs + operations | P3.5, M1-P3.27 | §7.7, AC-6 |
| M3-P3.10 | Implement stock purchase receipt service | Lots, last cost update, negative-lot reconciliation before positive stock | M1-P3.23 | §8.7, AC-8 |
| M3-P3.11 | Implement stock adjustment service and movement history | Count/damage adjustments with reason, per-variant history | M1-P3.24 | §8.7 |
| M3-P3.12 | Implement stock level/low-stock queries and valuation report | Role-aware levels (no cost for non-Gérant), Gérant valuation | P3.10, P3.11 | §8.7 |
| M3-P3.13 | Implement BC/BL PDF rendering and issue flow | Shared PDF infra, FR/AR/bilingual, deposits/balance, delivery lines, amount in words, write-once reprint | P3.1, P3.7, M2-P3.10–14 | §9 |
| M3-P3.14 | Implement dashboard queries | Quotes awaiting reply, jobs due/overdue, low stock, outstanding reste, Gérant margin summary | P3.2, P3.8, P3.12 | §3 |
| M3-P3.15 | Implement margin report queries | Gérant-only margin reporting over jobs/devis | P3.9 | §2.1, §3 |
| M3-P3.16 | Implement client detail query (P1) | Client's devis, jobs, payments, outstanding balance | P3.1, P3.8, M2-P3.1 | §8.4 E4-S3 |

### Phase 4 — Integration

| ID       | Task | Responsibility | Depends on | PRD / AC |
| -------- | ---- | -------------- | ---------- | -------- |
| M3-P4.1  | Build jobs list and detail page | Role-gated status actions, due/priority display, status/client filters, sorting | P3.2, M2-P4.2 | §8.6 |
| M3-P4.2  | Build operator "Mes travaux" board | Simplified board with no prices | P3.2, M2-P4.2 | §12, §2.1 |
| M3-P4.3  | Build consumption/waste logging UI | Actual/waste inputs, reason select/free text, "as estimated", warnings, Gérant variance | P3.5, P3.9 | §8.6, §12 |
| M3-P4.4  | Build deliveries UI | Partial delivery form, BL preview/save, delivered-qty locks | P3.7, P3.13 | §8.6 |
| M3-P4.5  | Build payments UI | Add payment, void with confirmation+reason, reste, paid-in-full indicator | P3.8 | §8.8, §12 |
| M3-P4.6  | Build stock management UI | Purchases, adjustments, movement history, low-stock list, role-aware costs | P3.10–P3.12 | §8.7 |
| M3-P4.7  | Build dashboard UI | Minimal role-aware cards per §3 | P3.14 | §3 |
| M3-P4.8  | Build reports UI | Margin and stock valuation reports, Gérant only | P3.12, P3.15 | §2.1 |
| M3-P4.9  | Build apply-revision-to-job UI | Revision diff and explicit confirmation before applying | P3.3 | §8.6 E6-S6 |
| M3-P4.10 | Build client detail page (P1) | Devis, jobs, payments, outstanding balance | P3.16, M2-P4.4 | §8.4 E4-S3 |
| M3-P4.11 | Build BC/BL save and print actions | Issue/preview/reprint stored documents via dialog | P3.13, M2-P4.11 | §8.9 |

### Phase 5 — Verification

| ID      | Task | Responsibility | Depends on | PRD / AC |
| ------- | ---- | -------------- | ---------- | -------- |
| M3-P5.1 | Add accept-devis crash-safety and soak tests | Forced process kill during accept-devis / job-start leaves all-or-nothing (AC-12) | M3-P3.1, M3-P3.4 | AC-12, §15 |
| M3-P5.2 | Add production-flow E2E test | Devis → job → production → delivery → payment; verify operator sees no prices | M3-P4.1–P4.11 | §15 |
| M3-P5.3 | Run M3 verification gate | Clean checks, AC-5–AC-10, AC-12, role checks | all M3 | skill §7.5 |

---

# M4 — Setup & Safety

**Objective:** production-ready onboarding, import/export, backup/restore, security hardening.
**Exit criteria:** wizard-to-first-devis works; unverified starter prices block send; AC-15 import preview; AC-13 migration rollback; AC-11 restore numbering; AC-3 full role suite.
**Task cards:** [M4-setup-safety.md](tasks/M4-setup-safety.md)

### Phase 3 — Logic

| ID       | Task | Responsibility | Depends on | PRD / AC |
| -------- | ---- | -------------- | ---------- | -------- |
| M4-P3.1  | Implement agency settings service and validation | All §6.1 settings fields with defaults and constraints | M1-P3.2 | §6.1 |
| M4-P3.2  | Implement logo upload processing | Resize, re-encode, enforce size limit | P3.1 | §8.1, edge 19 |
| M4-P3.3  | Implement user management service | Create/edit/disable accounts, last login, preserve history | M1-P3.3, M1-P3.4 | §8.1, edge 15 |
| M4-P3.4  | Implement recovery-code workflow | Generate/show-once/confirm at setup; verify for password recovery; document lost-both path | P3.3 | §5.4, edge 16 |
| M4-P3.5  | Implement auth hardening | Argon2id timing target ≥250 ms, idle auto-lock, manual switch user | P3.3, P3.4 | §5.4 |
| M4-P3.6  | Add starter catalog data | Editable fiche for bâche, vinyl, forex, dibond, flyers, cartes de visite, enseigne simple; all prices `needs_verification` | M1-P3.6, P3.1 | §8.1 E1-S2, Q5 |
| M4-P3.7  | Implement starter catalog load and price-confirm service | Load starter data and confirm/edit each flag with audit | P3.6 | §8.1, Q5 |
| M4-P3.8  | Enforce unverified-price blocking | Configurable (`block_unverified_prices`, default true) send/issue block until confirmed | P3.7, M2-P3.14 | §6.1, §17.1 |
| M4-P3.9  | Implement demo data enable/wipe service (P1) | Generate demo dataset and wipe in one audited action | P3.1 | §8.1 E1-S4 |
| M4-P3.10 | Implement import number parser | Accept DZ formats and DA/د.ج, flag ambiguities, output centimes | — | §11, AC-15 |
| M4-P3.11 | Implement CSV/XLSX import reader | UTF-8/Windows-1256 detection+override, XLSX sheet 1, saved header mapping per kind | P3.10 | §11 |
| M4-P3.12 | Implement import preview/validation pipeline | Valid/warning/error rows, error CSV, `import_batches` record, nothing written before confirm | P3.11 | §11, AC-15 |
| M4-P3.13 | Implement import commit transaction | Atomic or skip-invalid choice, duplicate policy skip/update/create, opening-stock cost rules | P3.12, M1-P3.6/9 | §11 |
| M4-P3.14 | Implement import adapters for materials, clients, opening stock | Map validated rows to each dataset's services | P3.13, M2-P3.2 | §8.1, §11 |
| M4-P3.15 | Implement CSV export service | Catalog, clients, stock, devis list, payments, audit log; UTF-8 BOM; role-filtered | M1-P3.5 | §8.10, §11 |
| M4-P3.16 | Implement `.pdbak` backup archive | DB snapshot + issued PDFs + manifest + checksum + optional password encryption | M1-P3.1, M2-P3.9 | §5.3 |
| M4-P3.17 | Implement automatic backup triggers | Close (throttled), scheduled daily, retention, configurable folder | P3.16, P3.1 | §5.3 |
| M4-P3.18 | Implement restore service | Validate checksum/schema, show date/counts, Gérant confirm, older-data warning, numbering sidecar protection + gap report | P3.16, M1-P3.11 | §5.3, AC-11 |
| M4-P3.19 | Wire startup migration safety | Automatic pre-migration backup, restore on failure, actionable error to UI | M0-P3.14, M0-P3.13 | §5.2, AC-13 |
| M4-P3.20 | Implement audit log query service | Filters by user/entity/date + chain verification endpoint | M1-P3.10 | §8.10 |
| M4-P3.21 | Harden Tauri command authorization and capabilities | Every command checks role; audit minimal capabilities/CSP (no shell/arbitrary FS/network) | M1-P3.5, M0-P3.21 | §5.4, AC-3 |

### Phase 4 — Integration

| ID       | Task | Responsibility | Depends on | PRD / AC |
| -------- | ---- | -------------- | ---------- | -------- |
| M4-P4.1  | Build first-run wizard UI | 6 steps: admin+recovery, identity/logo, defaults, catalog choice, opening stock, guided first devis | P3.1, P3.3, P3.4, P3.7 | §8.1 E1-S1 |
| M4-P4.2  | Build auth UI extras | Recovery-code confirmation, switch user, idle lock, recovery/forgot-password path | P3.4, P3.5, M2-P4.3 | §5.4, edge 16 |
| M4-P4.3  | Build user management UI | Create/edit/disable users, role assignment, history preserved | P3.3 | §8.1, edge 15 |
| M4-P4.4  | Build agency settings UI | Identity/logo, defaults, VAT/TVA block settings, price mode, backup schedule/folder/retention | P3.1, P3.2 | §6.1, §9.5 |
| M4-P4.5  | Build starter catalog onboarding UI | Browse/edit starter items, "à vérifier" badges, confirm action | P3.7 | §8.1, §12 |
| M4-P4.6  | Build import wizard UI | File/encoding override, column mapping, preview table, error CSV download, commit choice | P3.12–P3.14 | §11, AC-15 |
| M4-P4.7  | Build export actions UI | Export buttons for all supported datasets with role-aware availability | P3.15 | §11 |
| M4-P4.8  | Build backup/restore UI | Manual export, restore details/older warning/confirm, backup status | P3.16–P3.18 | §5.3, §12 |
| M4-P4.9  | Build audit log viewer UI | Filters + chain verification button and results | P3.20 | §8.10, AC-16 |
| M4-P4.10 | Build demo data toggle/wipe UI (P1) | Enable demo data and one-click wipe with confirmation | P3.9 | §8.1 E1-S4 |

### Phase 5 — Verification

| ID      | Task | Responsibility | Depends on | PRD / AC |
| ------- | ---- | -------------- | ---------- | -------- |
| M4-P5.1 | Add migration upgrade fixture tests | Every migration upgrades from every prior schema | M4-P3.19 | §15, AC-13 |
| M4-P5.2 | Add full per-role serialization permission suite | All commands/DTOs checked for absent cost/margin fields; AC-3 | M2–M4 | AC-3 |
| M4-P5.3 | Add import/export, backup/restore, wizard E2E tests | AC-15, AC-11 restore, AC-13, wizard success | M4-P4 | §15 |
| M4-P5.4 | Run M4 verification gate | Security/capability audit, clean checks, all M4 ACs | all M4 | skill §7.5 |

---

# M5 — Pilot

**Objective:** validate pricing accuracy, hardware targets, and real-agency usability in 2–3 agencies.
**Exit criteria:** pilot success metrics met or remediated; starter catalog validated; performance targets validated; prioritized fixes closed; go/no-go for v1.0.
**Task cards:** [M5-pilot.md](tasks/M5-pilot.md)

| ID       | Task | Responsibility | Depends on | PRD / refs |
| -------- | ---- | -------------- | ---------- | ---------- |
| M5-P1.1  | Decide Q2 product name/brand/installer identity | Record decision for installer/release use | M4 | §17.3 |
| M5-P1.2  | Decide Q6 licensing/distribution model | Record decision and settings impact | M4 | §17.3 |
| M5-P3.1  | Build pilot Windows installer candidate | Installable pilot build with WebView2 support and provisional branding | M4, P1.1/1.2 | §16 |
| M5-P5.1  | Benchmark target performance | 5000-item catalog search ≤150 ms, 20-line devis ≤200 ms, cold start ≤3 s on low-end PC | M5-P3.1 | AC-17, §5.6 |
| M5-P5.2  | Prepare pilot rollout kit | Install guide, feedback template, parallel-Excel procedure, anonymized devis collection | M5-P3.1 | §16 |
| M5-P5.3  | Run pilot in 2–3 agencies and collect Excel comparisons | On-site install, training, real usage, anonymized regression fixtures | P5.2 | §16, §15 |
| M5-P5.4  | Validate and correct starter catalog prices (Q5) | Confirm placeholder prices against agency actuals and update starter data | P5.3, M4-P3.6 | Q5 |
| M5-P6.1  | Obtain accountant review of TVA/legal wording (Q1) | Review optional informational block wording; update text if required | P5.3 | §9.5, Q1 |
| M5-P5.5  | Triage pilot findings into fix tasks | Add prioritized atomic fix cards to `PROGRESS.md` with owners | P5.3 | §16 |
| M5-P3.2  | Execute prioritized pilot fixes | Run each triaged fix card one at a time to verified completion | P5.5 | §16 |
| M5-P5.6  | Measure pilot success metrics at 4 weeks | First devis ≤30 min, ≥90% pricing within ±3%, zero data loss, ≥70% consumption logging | P5.3 | §16 |
| M5-P5.7  | Record validated/revised performance targets | Publish pilot report with measurements vs §5.6 provisional targets | P5.1 | §5.6 |
| M5-P6.2  | Pilot exit review and v1.0 go/no-go | Review metrics, open risks, validated catalog, and release readiness | P5.6, P5.7, P3.2 | §16 |

---

# v1.0 — Release

**Objective:** ship the Windows installer and FR/AR user and backup documentation.
**Exit criteria:** installer built and smoke-tested on clean Windows 10+ machines; upgrade preserves data; full automated suite green; docs complete; release sign-off.
**Task cards:** [v1.0-release.md](tasks/v1.0-release.md)

| ID      | Task | Responsibility | Depends on | PRD / refs |
| ------- | ---- | -------------- | ---------- | ---------- |
| R-P6.1  | Configure Windows bundle and installer | Identifier/icons/signing, WebView2 bootstrap, Win7/8.1 unsupported detection, size target ≤40 MB | M5 gate, Q2/Q6 | §5.5, edge 20 |
| R-P6.2  | Build Windows installer | Produce release artifact and record signing status | R-P6.1 | §5.5 |
| R-P5.1  | Run final QA regression suite | Full unit/property, migration, permissions, PDF golden, E2E, crash/soak; AC-1–AC-17 + §14 edge cases | M5 gate | §13–15 |
| R-P5.2  | Test clean install, offline use, upgrade, uninstall | Clean Windows 10+ install, offline flow, pilot→v1.0 data-preserving upgrade | R-P6.2 | §5.5, §16 |
| R-P6.3  | Write release documentation | FR/AR user guide, getting-started, features, settings, troubleshooting, backup guide, release notes | M5 | skill §9 |
| R-P5.3  | Final verification checklist and release sign-off | Complete `references/verification.md`, record evidence and handoff summary | all release tasks | skill §7.5–7.6 |
