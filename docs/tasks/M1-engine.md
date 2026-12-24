# M1 — Engine: Task Cards

Milestone objective: deliver the headless, fully tested domain engine with no UI dependency.
Depends on M0 verification gate. Execute one card per turn after reading `PROGRESS.md`.

---

### M1-P3.1 — Create initial schema migration
- **Responsibility:** Define the SQLite v1 schema for all PRD §6 tables and constraints.
- **Read:** `docs/PRD.md` §6; `db/src/migrations.rs`; `PROGRESS.md`.
- **Create/Change:** `db/migrations/0001_initial_schema.sql` (or format chosen in ADR-001), migration tests.
- **Depends on:** M0-P3.13.
- **Official docs:** not needed beyond SQLite syntax for installed version.
- **Shadcn components:** none.
- **Out of scope:** seed data; repository implementations.
- **Done when:** all §6 tables/constraints/indexes exist, common columns present, optimistic-lock version column added where needed (edge 14), migration checksum stable.
- **Checks:** `cargo test -p db`; fresh DB applies migration and schema assertions pass.
- **Docs to update:** dev (`architecture.md` data model).
- **Status:** done.
- **Outcome (2026-12-24):** `db/migrations/0001_initial_schema.sql` defines the complete SQLite v1 schema (30 `STRICT` domain tables + runner-owned `schema_migrations`, all PRD §6 tables/columns/constraints/indexes): common §4.3 columns on every domain table, integer money/qty/bp columns, JSON `json_valid` checks, enum CHECKs, FKs (`ON DELETE RESTRICT`), 52 named indexes, unique constraints (single-row settings, usernames/codes, document numbers, revision/line positions, numbering `(kind, year)`, volume bands), FIFO index `(variant_id, received_at, id)`, optimistic-lock `version` columns on `quotes`/`quote_revisions`/`quote_lines` (edge 14), `payments.amount_c > 0` with void-reason pairing, and `documents` blob-XOR-path plus write-once triggers (`DOCUMENT_WRITE_ONCE`). Embedded as migration 1 `initial_schema` in `MIGRATIONS`; `.gitattributes` forces LF for `*.sql` so checksum `83d9d264e7a84737bf2958b21e11a89c598422c0227e659f91165886c71f2f68` stays stable. `db/tests/initial_schema.rs` (2 tests) verifies fresh DB apply, stable checksum, idempotent rerun, exact tables/columns/common columns/`STRICT`/indexes/triggers, integrity/FK checks, settings defaults, FKs, enum checks, optimistic-lock update, payment void rules, write-once documents. `cargo fmt --check`, `cargo clippy -p print-studio-db --all-targets -- -D warnings`, `cargo test -p print-studio-db` (19 unit + 2 initial_schema + 1 migration_failure = 22 passed) exit 0. Quote-revision immutability and accepted-revision job rule remain service-transaction rules for quote/job services. Docs: `architecture.md` §4.1 + module map, migration README; user docs: no change.

### M1-P3.2 — Implement `agency_settings` repository and model
- **Responsibility:** Persist and load the single agency settings row.
- **Read:** `docs/PRD.md` §6.1; schema; `PROGRESS.md`.
- **Create/Change:** `db/src/repositories/settings.rs`; `core` model types if shared.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal repository.
- **Shadcn components:** none.
- **Out of scope:** settings UI; backup folder file operations.
- **Done when:** get/update round-trips all §6.1 fields with defaults (`show_tva_info=false`, `tva_rate_bp=1900`, `block_unverified_prices=true`).
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** done.
- **Outcome (2026-12-24):** Added `db/src/repositories/` (`mod.rs`, `settings.rs`) and crate-root re-exports: `AgencySettings` row record covers all §6.1 fields plus common columns as primitive types (`i64` centimes/bp/counts, exact language/mode strings, `bool` flags, `Option<Vec<u8>>` logo), `AgencySettings::with_defaults` mirrors the SQL defaults, `SettingsError::{Sqlite,NotFound,AlreadyExists}` with stable codes (`SQLITE`, `SETTINGS_NOT_FOUND`, `SETTINGS_ALREADY_EXISTS`). `get_agency_settings` loads the live singleton row (`None` if absent); `create_agency_settings` inserts id + name and lets SQL defaults fill `show_tva_info=false`, `tva_rate_bp=1900`, `block_unverified_prices=true`, language `fr`, rounding step `10000`, price mode `ht`, validity `30`, retention `14`, rejecting a second row as `AlreadyExists`; `update_agency_settings` writes every §6.1 field, preserves `id`/`created_at`/`created_by`/`deleted_at`, refreshes `updated_at`, returns the persisted row, and maps missing/soft-deleted rows to `NotFound`. 3 unit tests cover empty read, defaults + singleton, full §6.1 round-trip including logo bytes and clearing optional fields, missing row, and schema constraint failures leaving data unchanged. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p print-studio-db` (22 unit + 2 `initial_schema` + 1 `migration_failure` = 25 passed), `cargo test --workspace` exit 0. Docs: PROGRESS + architecture module map; user docs: no change.

### M1-P3.3 — Implement users repository
- **Responsibility:** Store and query user accounts including disable state and history.
- **Read:** `docs/PRD.md` §6.1; schema.
- **Create/Change:** `db/src/repositories/users.rs`.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal repository.
- **Shadcn components:** none.
- **Out of scope:** password hashing; UI; role guards.
- **Done when:** CRUD, disable, lookup by username/id, last login update work with tests.
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** done.
- **Outcome (2026-12-24):** Added `db/src/repositories/users.rs` plus crate-root re-exports: `User` row record covering every §6.1 field plus common columns, role (`gerant`/`commercial`/`operateur`) and UI-language (`fr`/`ar`) constants, `User::new` defaults (`ui_language=fr`, `is_active=true`, no login/recovery yet), and `UserError::{Sqlite,NotFound,AlreadyExists}` with stable codes (`SQLITE`, `USER_NOT_FOUND`, `USER_ALREADY_EXISTS`). `get_user_by_id` / `get_user_by_username` return live rows (`None` when absent/soft-deleted); `list_users` returns live accounts including disabled ones ordered by username then id; `create_user` inserts all account fields with SQL timestamps, maps unique id/username collisions to `AlreadyExists` via SQLite extended codes, and keeps CHECK/FK failures as `Sqlite`; `update_user` writes username/display name/role/password hash/ui language/is_active/recovery hash, preserves `id`/`created_at`/`created_by`/`last_login_at`/`deleted_at`, refreshes `updated_at`, returns the persisted row, and maps missing/soft-deleted ids to `NotFound`; `disable_user` sets `is_active=0` while keeping the row; `update_last_login` stamps `last_login_at`/`updated_at`; `soft_delete_user` disables and stamps `deleted_at` while keeping the row for history, hiding it from lookups/list and rejecting later updates. 3 unit tests cover defaults/CRUD/lookups/list/unique + constraint mappings, full update/last-login/disable/collision/missing-row paths, and soft-delete row/FK-history retention. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p print-studio-db` (25 unit + 2 `initial_schema` + 1 `migration_failure` = 28 passed), `cargo test --workspace` exit 0. Docs: PROGRESS + architecture module map; user docs: no change.

### M1-P3.4 — Implement auth service
- **Responsibility:** Provide credential hashing/verification, recovery verification, and session context.
- **Read:** `docs/PRD.md` §5.4, §6.1; `db/src/repositories/users.rs`.
- **Create/Change:** `src-tauri/src/services/auth.rs`; error types as needed.
- **Depends on:** M1-P3.3.
- **Official docs:** Argon2id crate/algorithm docs for chosen version.
- **Shadcn components:** none.
- **Out of scope:** login UI; idle auto-lock; recovery-code generation wizard.
- **Done when:** hash/verify credentials, verify recovery hash, return typed session context with role; tests cover success/failure.
- **Checks:** `cargo test -p src-tauri` or workspace test.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M1-P3.5 — Implement permission matrix and role guards in core
- **Responsibility:** Encode the §2.1 capability matrix as Rust authorization helpers.
- **Read:** `docs/PRD.md` §2.1, §5.4; `PROGRESS.md`.
- **Create/Change:** `core/src/permissions.rs` (or src-tauri shared model per architecture), tests.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: pure logic.
- **Shadcn components:** none.
- **Out of scope:** DTO omission; UI gating; command wiring.
- **Done when:** each role/capability combination from §2.1 is tested.
- **Checks:** `cargo test` permission tests.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M1-P3.6 — Implement catalog repositories
- **Responsibility:** Persist categories, materials, variants, and operations.
- **Read:** `docs/PRD.md` §6.1, §8.2; schema.
- **Create/Change:** `db/src/repositories/catalog.rs` (or split per entity only if needed).
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal repository.
- **Shadcn components:** none.
- **Out of scope:** templates; pricing rules; stock.
- **Done when:** CRUD + soft delete + lookup for each entity, with tests including variant roll/sheet fields.
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.7 — Implement template repositories
- **Responsibility:** Persist product templates and their BOM/operations/kit children.
- **Read:** `docs/PRD.md` §6.1; schema.
- **Create/Change:** `db/src/repositories/templates.rs`.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal repository.
- **Shadcn components:** none.
- **Out of scope:** BOM resolving; pricing.
- **Done when:** template with materials/operations/kit items round-trips in a transaction with tests.
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.8 — Implement pricing repositories
- **Responsibility:** Persist client tiers, pricing rules, and volume tiers.
- **Read:** `docs/PRD.md` §6.1, §7.1; schema.
- **Create/Change:** `db/src/repositories/pricing.rs`.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal repository.
- **Shadcn components:** none.
- **Out of scope:** rule resolution; pricing pipeline.
- **Done when:** CRUD for rules + volume bands with ordering/filtering and tests.
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.9 — Implement stock repositories
- **Responsibility:** Persist purchases, purchase lines, stock lots, and movements.
- **Read:** `docs/PRD.md` §6.2; schema.
- **Create/Change:** `db/src/repositories/stock.rs`.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal repository.
- **Shadcn components:** none.
- **Out of scope:** FIFO algorithm; purchase workflows.
- **Done when:** transactional create/query for lots/movements/purchases with invariant query support and tests.
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.10 — Implement audit repository and hash-chained audit service
- **Responsibility:** Append tamper-evident audit entries and verify the chain.
- **Read:** `docs/PRD.md` §6.3, AC-16; schema.
- **Create/Change:** `db/src/repositories/audit.rs`; `core/src/audit.rs` or service per architecture.
- **Depends on:** M1-P3.1.
- **Official docs:** SHA-256 crate docs for chosen version.
- **Shadcn components:** none.
- **Out of scope:** audit viewer UI; hooks into all commands (added per feature).
- **Done when:** append records `prev_hash`/`hash` chain; verification passes clean chain and fails when a row is externally altered; tested.
- **Checks:** `cargo test`; include tamper test.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M1-P3.11 — Implement numbering service
- **Responsibility:** Assign gap-free document numbers per kind/year and protect high-water marks.
- **Read:** `docs/PRD.md` §5.3, §9.2, AC-11; schema.
- **Create/Change:** `core/src/numbering.rs`; `db/src/repositories/numbering.rs`; sidecar read/write helper.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: file I/O + DB logic.
- **Shadcn components:** none.
- **Out of scope:** PDF issuance transaction wiring (M2/M3); UI.
- **Done when:** assign inside caller transaction (no gaps on rollback), persist sidecar high-water mark, compute restore `next=max(restored,sidecar)`, report gaps; tested including rollback and restore.
- **Checks:** `cargo test` numbering tests.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M1-P3.12 — Implement typed serializable domain errors
- **Responsibility:** Provide one typed, serializable error model for core and Tauri boundaries.
- **Read:** `SKILL.md` §4; `docs/PRD.md` edge 1; architecture.
- **Create/Change:** `src-tauri/src/errors/` + core error types; tests.
- **Depends on:** M1-P3.1.
- **Official docs:** serde/thiserror docs for chosen versions if used.
- **Shadcn components:** none.
- **Out of scope:** UI error rendering.
- **Done when:** domain errors serialize with stable codes including `PIECE_TOO_WIDE`, avoid `unwrap/expect`; tests cover serialization.
- **Checks:** `cargo test`; clippy `-D warnings`.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M1-P3.13 — Implement purchase-unit conversion and `unit_cost_mc` derivation
- **Responsibility:** Convert purchase quantities/costs into base-unit quantities and milli-centime unit costs.
- **Read:** `docs/PRD.md` §4.1–4.2, §6.2; `core/src/rounding.rs`.
- **Create/Change:** `core/src/units.rs` and tests.
- **Depends on:** M0-P3.6, M0-P3.2.
- **Official docs:** not needed: PRD arithmetic.
- **Shadcn components:** none.
- **Out of scope:** stock lot creation; purchase repository.
- **Done when:** purchase unit factor conversions (roll 50 m → 50 000 milli-m, bottle 1 l → 1000 ml) and derived `unit_cost_mc` match PRD with tests.
- **Checks:** `cargo test -p core`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.14 — Implement material costing service policies
- **Responsibility:** Apply the correct material-cost policy per material type and template option.
- **Read:** `docs/PRD.md` §7.3–7.4; `core/src/materials/roll.rs`; `core/src/imposition.rs`; `db/src/repositories/catalog.rs`.
- **Create/Change:** `core/src/costing.rs` (or service module); tests.
- **Depends on:** M1-P3.13, M0-P3.4, M0-P3.7.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** pricing markup; stock movements.
- **Done when:** roll full_width/exact_area, rigid fractional/whole_sheets, digital print sheets with double-sided print units, and `track_stock=false` cost inclusion are implemented and tested.
- **Checks:** `cargo test -p core`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.15 — Implement operation cost rules
- **Responsibility:** Resolve and cost all template operation unit rules.
- **Read:** `docs/PRD.md` §7.5; `core/src/operations.rs`; `db/src/repositories/catalog.rs`.
- **Create/Change:** service/domain module; tests for each unit rule and min charge.
- **Depends on:** M1-P3.12, M0-P3.5.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** template BOM resolution of which operations apply (next card).
- **Done when:** `printed_area` (x sides), `per_piece`, `perimeter_m`, `length_m`, `hours`, `fixed` and `min_charge_c` behave per §7.5 with tests.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.16 — Implement template BOM resolver
- **Responsibility:** Resolve template materials/params/variants and operations into quote-line inputs.
- **Read:** `docs/PRD.md` §6.1, §7.3–7.5, §8.2; `db/src/repositories/templates.rs`; costing + ops modules.
- **Create/Change:** `core/src/templates.rs` (BOM resolver), tests.
- **Depends on:** M1-P3.6, M1-P3.7, M1-P3.14, M1-P3.15.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** pricing rules; kit expansion; PDF.
- **Done when:** a template with materials (variant chosen at quote time, consumption rules/params) and operations produces deterministic resolved line inputs; tests cover roll, sheet, double-sided, and missing variant.
- **Checks:** `cargo test`.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M1-P3.17 — Implement kit expansion
- **Responsibility:** Expand composite kit templates into child template lines with quantities.
- **Read:** `docs/PRD.md` §6.1; `core/src/templates.rs`.
- **Create/Change:** kit expansion module (`core/src/kits.rs` or in templates); tests.
- **Depends on:** M1-P3.16.
- **Official docs:** not needed: PRD rule.
- **Shadcn components:** none.
- **Out of scope:** kit pricing rules; nested cycle guard if needed (include validation).
- **Done when:** `template_kit_items.qty_rule` expands deterministically and rejects cycles; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.18 — Implement pricing rule resolver
- **Responsibility:** Select applicable pricing rules deterministically by scope/priority/id.
- **Read:** `docs/PRD.md` §7.1; `db/src/repositories/pricing.rs`.
- **Create/Change:** `core/src/pricing_rules.rs`, tests.
- **Depends on:** M1-P3.8.
- **Official docs:** not needed: PRD rule.
- **Shadcn components:** none.
- **Out of scope:** applying pipeline steps (separate cards).
- **Done when:** specificity material/template > category > all, higher priority then lowest rule id; resolves margin/volume/client/min-charge rules with active flags; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.19 — Implement quote-line pricing service
- **Responsibility:** Compute quote-line costs, price steps, and full breakdown snapshot.
- **Read:** `docs/PRD.md` §7.1–7.5; `core/src/pricing.rs`; BOM resolver; rule resolver.
- **Create/Change:** service module (`core/src/line_pricing.rs` or `src-tauri/src/services/pricing.rs`), tests.
- **Depends on:** M1-P3.16, M1-P3.18.
- **Official docs:** not needed: PRD pipeline.
- **Shadcn components:** none.
- **Out of scope:** persistence of quote lines; PDF.
- **Done when:** volume tiers (`unit_price_c` replaces P1, `margin_bp` recomputes), client adjustments (discount_bp; margin_override_bp never raises), manual discounts, line min, rounding, override, and breakdown JSON all match §7.1; V1 regression re-verified through service.
- **Checks:** `cargo test`; AC-1 V1 test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.20 — Implement discount/override validation service
- **Responsibility:** Validate discount/override inputs against reason and margin-floor rules.
- **Read:** `docs/PRD.md` §7.1, §7.8, AC-9; `core/src/pricing.rs`.
- **Create/Change:** validation module/service; tests.
- **Depends on:** M1-P3.19, M1-P3.10.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** approval workflow (M2); UI flags.
- **Done when:** reason required when discount/override > 0 or override exists; percentage/fixed bounds; below-floor calculation flagged; override sets P_final and floor check; audit payload available.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.21 — Implement job-level totals calculation
- **Responsibility:** Compute document subtotal, discounts, minimum, rounding, and balance.
- **Read:** `docs/PRD.md` §7.2; `core/src/pricing.rs`.
- **Create/Change:** `core/src/totals.rs`, tests.
- **Depends on:** M0-P3.6.
- **Official docs:** not needed: PRD formula.
- **Shadcn components:** none.
- **Out of scope:** payments storage; quote persistence.
- **Done when:** subtotal = sum of already rounded line finals, doc discount (%/fixed) with reason, `max(after_disc, job_min)` + rounding, `job_min_applied`, `reste_c` from non-voided payments; tested.
- **Checks:** `cargo test -p core`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.22 — Implement FIFO consumption service
- **Responsibility:** Consume stock across lots with negative-stock fallback inside a transaction.
- **Read:** `docs/PRD.md` §7.6, AC-5, AC-8; `db/src/repositories/stock.rs`; `core/src/stock/fifo.rs`.
- **Create/Change:** `src-tauri/src/services/stock_consume.rs` (or domain+repo service), tests.
- **Depends on:** M1-P3.9, M0-P3.8.
- **Official docs:** chosen SQLite transaction docs.
- **Shadcn components:** none.
- **Out of scope:** purchase receipt; job lifecycle; actual consumption logging.
- **Done when:** consumes oldest lots (tie id), creates one movement per crossed lot with lot cost, remainder uses auto-created negative lot at last purchase cost with warning, `track_stock=false` creates no movements; tested with V2.
- **Checks:** `cargo test`.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M1-P3.23 — Implement purchase receipt service
- **Responsibility:** Record purchases as lots and reconcile negative stock first.
- **Read:** `docs/PRD.md` §7.6, AC-8; `db/src/repositories/stock.rs`; `core/src/units.rs`.
- **Create/Change:** `src-tauri/src/services/purchases.rs` (or equivalent), tests.
- **Depends on:** M1-P3.22.
- **Official docs:** chosen SQLite transaction docs.
- **Shadcn components:** none.
- **Out of scope:** purchase UI; supplier module.
- **Done when:** creates purchase + lines + lots, updates variant last purchase cost, consumes negative lot before positive stock, all in one transaction; tested.
- **Checks:** `cargo test`; AC-8 test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.24 — Implement stock adjustment service
- **Responsibility:** Apply manual count/damage adjustments with reasons and movement history.
- **Read:** `docs/PRD.md` §8.7; stock repositories.
- **Create/Change:** `src-tauri/src/services/stock_adjustments.rs`, tests.
- **Depends on:** M1-P3.9.
- **Official docs:** not needed: repository logic.
- **Shadcn components:** none.
- **Out of scope:** UI; purchase entry.
- **Done when:** signed adjust movements post with reason and audit; movement history query per variant returns ordered rows; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.25 — Implement actual/waste delta service and variance storage
- **Responsibility:** Reconcile estimated consumption with actual and waste quantities.
- **Read:** `docs/PRD.md` §7.6, AC-6; stock consume service; schema.
- **Create/Change:** `src-tauri/src/services/job_consumption.rs`, tests.
- **Depends on:** M1-P3.22.
- **Official docs:** not needed: PRD logic.
- **Shadcn components:** none.
- **Out of scope:** UI; cancellation reversal.
- **Done when:** logging actual_qty_m/waste_qty_m + reason posts `consume_actual`/`waste` deltas (actual − estimated), can be +/-; variance cost stored on job; tested with AC-6 (12 m estimated → actual 13.5 m, +1.5 m).
- **Checks:** `cargo test`; AC-6 test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.26 — Implement job cancellation reversal service
- **Responsibility:** Reverse estimated stock movements while keeping logged actual/waste.
- **Read:** `docs/PRD.md` §7.6, AC-7; stock services.
- **Create/Change:** `src-tauri/src/services/job_cancel.rs`, tests.
- **Depends on:** M1-P3.25.
- **Official docs:** not needed: PRD logic.
- **Shadcn components:** none.
- **Out of scope:** job status UI; delivery logic.
- **Done when:** reversal movements restore estimated quantities while actual/waste remain consumed; tested for job in production with waste (AC-7).
- **Checks:** `cargo test`; AC-7 test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.27 — Implement estimated vs actual margin service
- **Responsibility:** Calculate estimated and actual job margins from costs and movement lots.
- **Read:** `docs/PRD.md` §7.7; stock movements; job totals.
- **Create/Change:** `core/src/margins.rs` or service; tests.
- **Depends on:** M1-P3.21, M1-P3.25.
- **Official docs:** not needed: PRD formulas.
- **Shadcn components:** none.
- **Out of scope:** Gérant-only role DTO gate (M1-P3.28); UI.
- **Done when:** `estimated_margin_bp = floor((total_c − C_est) × 10000 / total_c)`; actual uses FIFO lot costs of actual+waste plus operation costs; tested including zero total handling rule if defined.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.28 — Define role-specific DTO mapping with serialization tests
- **Responsibility:** Omit cost/margin fields from non-Gérant DTO payloads.
- **Read:** `docs/PRD.md` §2.1, §5.4, AC-3; `core/src/permissions.rs`.
- **Create/Change:** `src-tauri/src/models/dto/` mapping helpers + tests.
- **Depends on:** M1-P3.5.
- **Official docs:** serde docs for chosen version.
- **Shadcn components:** none.
- **Out of scope:** commands not yet implemented; UI.
- **Done when:** serde serialization tests prove Commercial and Opérateur payloads contain no cost/margin/breakdown-cost fields; Gérant payload retains them.
- **Checks:** `cargo test`; AC-3 foundational test.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M1-P3.29 — Add property-based engine tests
- **Responsibility:** Prove pricing, rounding, and stock invariants across generated inputs.
- **Read:** `docs/PRD.md` §7.9, §15; core modules.
- **Create/Change:** `core/tests/properties.rs` (or module tests).
- **Depends on:** M1-P3.19–P3.27.
- **Official docs:** property-test crate docs for chosen version.
- **Shadcn components:** none.
- **Out of scope:** UI; PDF.
- **Done when:** tests cover monotonicity (except volume tiers), idempotent recalculation, rounding invariants, and `Σ lot movements = remaining` (negative lot allowed).
- **Checks:** `cargo test`; property suite passes.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P3.30 — Add migration schema fixture tests
- **Responsibility:** Verify fresh database schema and repository CRUD through migrations.
- **Read:** `db/src/migrations.rs`; schema.
- **Create/Change:** `db/tests/schema_fixtures.rs`.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal tests.
- **Shadcn components:** none.
- **Out of scope:** future migrations (added per migration).
- **Done when:** fresh DB applies all migrations and basic inserts/queries succeed with constraints enforced (FKs on, soft delete, immutability triggers if used).
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M1-P5.1 — Run M1 verification gate
- **Responsibility:** Confirm engine exit criteria and record evidence.
- **Read:** `references/verification.md`; `PROGRESS.md`; `docs/tasks/M1-engine.md`.
- **Create/Change:** `docs/dev/PROGRESS.md` (+ evidence table).
- **Depends on:** all M1 tasks.
- **Official docs:** not needed: project verification.
- **Shadcn components:** none.
- **Out of scope:** M2 work before gate.
- **Done when:** workspace fmt/clippy/test pass, AC-1/2/5/16 verified, property and migration tests green, no-float check passes.
- **Checks:** run full commands per `references/verification.md`; paste results.
- **Docs to update:** dev (`PROGRESS.md`).
- **Status:** todo.
