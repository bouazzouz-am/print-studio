# M2 — Quoting: Task Cards

Milestone objective: complete client-to-issued-devis flow with revisions, PDFs, numbering, and role-aware UI.
Depends on M1 verification gate. UI tasks must follow locked `docs/dev/design.md` and search/install shadcn via MCP/CLI only.

---

### M2-P3.1 — Implement clients repository
- **Responsibility:** Persist clients with soft delete, duplicate-phone lookup, tier reference, fiscal IDs.
- **Read:** `docs/PRD.md` §6.1, §8.4; schema; `PROGRESS.md`.
- **Create/Change:** `db/src/repositories/clients.rs`, tests.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal repository.
- **Shadcn components:** none.
- **Out of scope:** service/UI; client merge (non-goal).
- **Done when:** CRUD, soft delete filter, duplicate phone normalized lookup, tier FK work with tests.
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.2 — Implement clients service and typed commands
- **Responsibility:** Expose client create/edit/search with duplicate warning and role-aware DTOs.
- **Read:** `docs/PRD.md` §2.1, §8.4; `db/src/repositories/clients.rs`; permissions.
- **Create/Change:** `src-tauri/src/services/clients.rs`; `src-tauri/src/commands/clients.rs`; generated bindings; tests.
- **Depends on:** M2-P3.1.
- **Official docs:** command/binding docs per ADR-002.
- **Shadcn components:** none.
- **Out of scope:** UI screens; merging duplicates.
- **Done when:** commands enforce role permissions, return duplicate-phone warning without blocking, and client DTOs contain no cost fields; tested.
- **Checks:** `cargo test`; typecheck after binding regeneration.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M2-P3.3 — Implement quote repository
- **Responsibility:** Persist quotes, revisions, and lines with immutability and optimistic versioning.
- **Read:** `docs/PRD.md` §6.3–6.4, AC-4, edge 14; schema.
- **Create/Change:** `db/src/repositories/quotes.rs`, tests.
- **Depends on:** M1-P3.1.
- **Official docs:** not needed: internal repository.
- **Shadcn components:** none.
- **Out of scope:** business rules for transitions; PDF.
- **Done when:** stale version update is rejected; revisions ≥ `envoye` reject edits; R1 row stays byte-identical after R2 creation; tested.
- **Checks:** `cargo test -p db`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.4 — Implement quote creation/edit service
- **Responsibility:** Create/edit draft quotes from template lines with live recalculation and version checks.
- **Read:** `docs/PRD.md` §7.1, §8.5, edge 14; quote repo; line pricing service; clients.
- **Create/Change:** `src-tauri/src/services/quotes.rs`; commands; tests.
- **Depends on:** M2-P3.3, M1-P3.19.
- **Official docs:** binding/command docs as needed.
- **Shadcn components:** none.
- **Out of scope:** status transitions beyond draft; PDF; UI.
- **Done when:** draft lines pick template/variant/dimensions/qty/options, store inputs + breakdown snapshot, recalc totals, reject stale saves; tested.
- **Checks:** `cargo test`; V1 regression through service.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.5 — Implement quote status workflow
- **Responsibility:** Enforce quote statuses, expiry, backfilled acceptance, and auditing.
- **Read:** `docs/PRD.md` §6.3, §8.5, edge 5; quotes service; audit service.
- **Create/Change:** status module in `services/quotes.rs` or `services/quote_status.rs`; tests.
- **Depends on:** M2-P3.3, M1-P3.10.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** job creation; UI.
- **Done when:** brouillon → envoye → accepte/refuse/expire; auto-expire after `valid_until`; accept can backfill date+note; each change audited; immutability kicks in at `envoye`; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.6 — Implement quote revision service
- **Responsibility:** Revise sent quotes by creating new revisions while preserving old ones read-only.
- **Read:** `docs/PRD.md` §6.3–6.4, §8.5, AC-4; quotes service.
- **Create/Change:** revision module in `services/quotes.rs`; diff model; tests.
- **Depends on:** M2-P3.3, M2-P3.5.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** diff UI; applying revision to job (M3).
- **Done when:** creates R(n+1) with copied lines, old revision read-only and identical, returns structured differences (line adds/edits/removals/totals); tested.
- **Checks:** `cargo test`; AC-4 repository/service test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.7 — Implement margin-floor approval workflow service
- **Responsibility:** Flag below-floor lines and manage Commercial requests / Gérant approvals.
- **Read:** `docs/PRD.md` §7.8, AC-9; quote discount service; permissions; audit.
- **Create/Change:** `src-tauri/src/services/quote_approvals.rs`; schema additions if needed via new migration; tests.
- **Depends on:** M2-P3.5, M1-P3.20.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** UI; job creation.
- **Done when:** below-floor send is blocked; Commercial can request; Gérant approval records user/time/reason, unblocks, audits; tested with AC-9.
- **Checks:** `cargo test`; AC-9 test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.8 — Implement quote duplication service (P1)
- **Responsibility:** Duplicate an existing quote into a fresh draft.
- **Read:** `docs/PRD.md` §8.5 E5-S6; quotes service.
- **Create/Change:** duplication function/command; tests.
- **Depends on:** M2-P3.4.
- **Official docs:** not needed: internal feature.
- **Shadcn components:** none.
- **Out of scope:** revision history copying.
- **Done when:** new draft has copied lines/params with no number and independent revisions; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.9 — Implement write-once document store
- **Responsibility:** Store issued PDF documents immutably with SHA-256 integrity checks.
- **Read:** `docs/PRD.md` §6.3–6.4, §9; schema.
- **Create/Change:** `src-tauri/src/services/document_store.rs`; commands; tests.
- **Depends on:** M1-P3.1.
- **Official docs:** file I/O + SHA-256 crate docs for chosen versions.
- **Shadcn components:** none.
- **Out of scope:** PDF rendering; document numbering.
- **Done when:** put-once/get verifies sha256, rejects overwrite, handles missing/corrupt file with typed error; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M2-P3.10 — Implement devis PDF rendering
- **Responsibility:** Render devis documents with two built-in templates and B&W mode.
- **Read:** `docs/PRD.md` §9.3–9.4; ADR-003; `agency_settings` repo.
- **Create/Change:** `src-tauri/src/services/pdf/` devis renderer + templates; tests.
- **Depends on:** M0-P3.18, M1-P3.2.
- **Official docs:** chosen PDF engine docs for installed version.
- **Shadcn components:** none.
- **Out of scope:** BC/BL; issue transaction; UI.
- **Done when:** header/logo/agency fields, client block, number/date/revision, validity, line table, total, cachet/signature, footer, FR/AR/bilingual (AR above FR per block), B&W mode render without costs/margins; golden images pass.
- **Checks:** PDF render tests/golden images on Windows; report outputs.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M2-P3.11 — Implement amount-in-words conversion
- **Responsibility:** Convert money totals to French and Arabic words for documents.
- **Read:** `docs/PRD.md` §9.3; locale rules.
- **Create/Change:** `core/src/amount_words.rs` (FR/AR) + tests.
- **Depends on:** M2-P3.10.
- **Official docs:** not needed: linguistic rules, verified by tests.
- **Shadcn components:** none.
- **Out of scope:** other languages.
- **Done when:** centimes and dinars handled with correct FR/AR grammar for zero, hundreds, thousands, millions; tested.
- **Checks:** `cargo test -p core`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.12 — Implement optional informational HT/TVA/TTC block
- **Responsibility:** Add optional informational tax lines to documents with default-off behavior.
- **Read:** `docs/PRD.md` §9.5, Q1; settings repo; PDF renderer.
- **Create/Change:** tax block helper in PDF service; tests.
- **Depends on:** M2-P3.10.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** fiscal invoice, timbre, G50 (non-goals).
- **Done when:** block appears only when `show_tva_info=true`; computes HT/TVA/TTC from job total with half-up to centime using `tva_rate_bp`; labelled informational; tested.
- **Checks:** `cargo test`; PDF snapshot test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.13 — Implement missing-translation fallback flagging
- **Responsibility:** Fall back to the other language and flag affected lines in preview.
- **Read:** `docs/PRD.md` §9.4; document renderer.
- **Create/Change:** preview/language handling in PDF service; tests.
- **Depends on:** M2-P3.10.
- **Official docs:** not needed: PRD rule.
- **Shadcn components:** none.
- **Out of scope:** auto-translation.
- **Done when:** missing FR/AR item name falls back and returns flag list for preview; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.14 — Implement devis issue transaction and reprint
- **Responsibility:** Issue numbered devis atomically and reprint the stored PDF.
- **Read:** `docs/PRD.md` §6.4, §9.2, AC-4, AC-11; numbering service; document store; PDF renderer.
- **Create/Change:** `src-tauri/src/services/document_issue.rs`; commands; tests.
- **Depends on:** M2-P3.9, M2-P3.10, M1-P3.11.
- **Official docs:** chosen SQLite txn docs.
- **Shadcn components:** none.
- **Out of scope:** UI dialog; BC/BL issue (M3).
- **Done when:** DEV-YYYY-NNNN assigned at issue inside one transaction with PDF + document row + snapshot_json + sha256; drafts stay unnumbered; reprint reads stored PDF and verifies hash; filename convention returned; tested for rollback/concurrent issue.
- **Checks:** `cargo test`; AC-4/AC-11 tests.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.15 — Implement client-side i18n provider and FR/AR catalogs
- **Responsibility:** Provide per-user FR/AR UI translations and RTL direction without route prefixes.
- **Read:** `docs/PRD.md` §10; `design.md`; M0 i18n proof.
- **Create/Change:** `src/features/i18n/` (provider/catalogs), `src/app/` root wiring.
- **Depends on:** M0-P3.19.
- **Official docs:** i18n library docs if used.
- **Shadcn components:** none.
- **Out of scope:** document PDF translations (done in Rust).
- **Done when:** per-user setting switches language/direction; catalogs bundled; no locale route prefixes; tested utilities.
- **Checks:** frontend typecheck/lint/test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.16 — Implement locale formatting and search utilities
- **Responsibility:** Format money/dates/numbers and normalize FR/AR search text.
- **Read:** `docs/PRD.md` §10; `PROGRESS.md`.
- **Create/Change:** `src/lib/format.ts`, `src/lib/search.ts` + tests.
- **Depends on:** M2-P3.15.
- **Official docs:** not needed: pure utilities.
- **Shadcn components:** none.
- **Out of scope:** DB search indexing (service-side normalization).
- **Done when:** money `12 500 DA` with decimals only when non-zero, dates `DD/MM/YYYY`, Western digits, Arabic diacritic stripping/alef-ya-ta-marbuta unification, FR accent-insensitive tests pass.
- **Checks:** test script.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.1 — Install required shadcn primitives
- **Responsibility:** Install UI primitives needed by quoting screens through MCP search + CLI.
- **Read:** `SKILL.md` §1; `design.md`; `references.md`; `docs/dev/components.md`.
- **Create/Change:** `components.json`/UI files via CLI; `docs/dev/components.md`.
- **Depends on:** M2-P3.15, M0-P1.9.
- **Official docs:** shadcn/ui docs for installed version.
- **Shadcn components:** verify availability via MCP for forms, tables, dialogs, selects, buttons, badges, tabs, alerts per locked design.
- **Out of scope:** hand-writing/copying shadcn components; custom components without approval.
- **Done when:** needed primitives installed by CLI and recorded; no edits inside `components/ui/`.
- **Checks:** frontend typecheck/lint/build.
- **Docs to update:** dev (`components.md`).
- **Status:** todo.

### M2-P4.2 — Build app shell with role-aware navigation
- **Responsibility:** Implement the locked design shell with role-aware nav, themes, font scale, and RTL mirroring.
- **Read:** `design.md`; `docs/PRD.md` §10, §12; M2-P4.1; auth service.
- **Create/Change:** `src/components/` shell/layout components; `src/app/` layout/routes.
- **Depends on:** M2-P4.1, M0-P2.2, M1-P3.4.
- **Official docs:** framework/layout docs as needed.
- **Shadcn components:** use installed primitives per design.
- **Out of scope:** feature page content; business logic.
- **Done when:** nav renders items per role, light/dark + font scale work, RTL mirrors tables/icons/nav; loading/empty states available.
- **Checks:** frontend typecheck/lint/build + runtime smoke in FR/AR.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M2-P4.3 — Build login screen
- **Responsibility:** Provide credential login screen wired through hook→service→adapter.
- **Read:** `docs/PRD.md` §5.4; auth service/commands; `design.md`.
- **Create/Change:** `src/features/auth/` components/hooks/services/schemas; route.
- **Depends on:** M1-P3.4, M2-P4.2.
- **Official docs:** form/validation library docs if used.
- **Shadcn components:** installed form/input/button/alert primitives.
- **Out of scope:** recovery flow, auto-lock, switch user (M4).
- **Done when:** login calls adapter (no direct invoke), shows loading/error states, establishes session role for UI.
- **Checks:** frontend typecheck/lint/test; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.4 — Build clients list/search and create/edit form
- **Responsibility:** Deliver client management UI with duplicate-phone warning.
- **Read:** `docs/PRD.md` §8.4; `design.md`; clients commands; M2-P4.1.
- **Create/Change:** `src/features/clients/` components/hooks/services/schemas; route.
- **Depends on:** M2-P3.2, M2-P4.1.
- **Official docs:** form/table library docs if used.
- **Shadcn components:** installed table/dialog/form/badge/input primitives via MCP.
- **Out of scope:** page sections for jobs/payments (M3); merge.
- **Done when:** list/search, create/edit, soft delete/archive, fiscal fields, duplicate-phone warning, loading/empty/error states work.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.5 — Build pricing rules administration UI
- **Responsibility:** Provide CRUD screens for pricing rules, volume tiers, and client tiers.
- **Read:** `docs/PRD.md` §8.3; `design.md`; pricing commands/repositories.
- **Create/Change:** `src/features/pricing/` components/hooks/services/schemas; route.
- **Depends on:** M1-P3.8, M2-P4.1.
- **Official docs:** form/table docs as needed.
- **Shadcn components:** installed primitives via MCP.
- **Out of scope:** invoice/accounting; template editing UI (catalog UI added as needed for M2? See note).
- **Done when:** Gérant can CRUD scopes/steps/priority/volume bands/min charges and client tiers; non-Gérant cannot access; states handled.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.6 — Build quote list page
- **Responsibility:** List/search/filter quotes by status and client.
- **Read:** `docs/PRD.md` §8.5; `design.md`; quote commands.
- **Create/Change:** `src/features/quotes/` list components/hooks/services; route.
- **Depends on:** M2-P3.3, M2-P4.1.
- **Official docs:** not needed beyond framework docs.
- **Shadcn components:** installed table/input/select/badge primitives via MCP.
- **Out of scope:** editor; PDF dialog.
- **Done when:** role-appropriate actions and filters work; loading/empty/error states present.
- **Checks:** typecheck/lint/test/build.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.7 — Build keyboard-first quote editor
- **Responsibility:** Implement quote line entry with efficient keyboard flow and live totals.
- **Read:** `docs/PRD.md` §8.5, §12; quote service; clients; catalog commands needed for line pickers.
- **Create/Change:** `src/features/quotes/editor/` components/hooks/schemas; route.
- **Depends on:** M2-P3.4, M2-P3.16, M2-P4.1.
- **Official docs:** form docs as needed.
- **Shadcn components:** installed form/select/input/table/button/card primitives via MCP.
- **Out of scope:** catalog template builder UI (if needed, add dedicated atomic card before this).
- **Done when:** pick client, add template lines (variant/dimensions/qty/options), Tab through fields, live recalc, discount/override reason, save with stale-save error handling.
- **Checks:** typecheck/lint/test/build; keyboard runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.8 — Build quote line breakdown view
- **Responsibility:** Display calculation breakdown per role with correct markup/margin labels.
- **Read:** `docs/PRD.md` §7.8, §8.3; breakdown commands/DTOs; `design.md`.
- **Create/Change:** breakdown component in `src/features/quotes/`; tests for label rendering.
- **Depends on:** M2-P3.4, M1-P3.19.
- **Official docs:** not needed.
- **Shadcn components:** installed dialog/accordion/tooltip/table primitives via MCP.
- **Out of scope:** exposing cost data to non-Gérant DTOs.
- **Done when:** Gérant sees costs/margins breakdown; Commercial sees price steps only; labels "Majoration sur coût" / "Marge sur prix" distinct in FR/AR.
- **Checks:** typecheck/lint/test/build; role payload test still passes.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.9 — Build margin-floor flag and approval UI
- **Responsibility:** Surface below-floor flags and let roles request/approve within permissions.
- **Read:** `docs/PRD.md` §7.8, AC-9; approval service; `design.md`.
- **Create/Change:** approval components in `src/features/quotes/`.
- **Depends on:** M2-P3.7, M2-P4.7.
- **Official docs:** not needed.
- **Shadcn components:** installed alert/dialog/textarea/button/badge primitives via MCP.
- **Out of scope:** overriding approval rules.
- **Done when:** flags visible; Commercial sees request action; Gérant sees approve/deny with reason; send disabled until approved.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.10 — Build quote revision diff and actions
- **Responsibility:** Show revision differences and wire revise/duplicate actions.
- **Read:** `docs/PRD.md` §8.5; revision/diff service; `design.md`.
- **Create/Change:** revision components in `src/features/quotes/`.
- **Depends on:** M2-P3.6, M2-P3.8.
- **Official docs:** not needed.
- **Shadcn components:** installed table/dialog/tabs/badge primitives via MCP.
- **Out of scope:** job revision application (M3).
- **Done when:** diff view shows line/total changes, old revisions read-only, revise produces new revision and reloads, duplicate creates draft.
- **Checks:** typecheck/lint/test/build.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.11 — Build PDF issue/preview dialog
- **Responsibility:** Let users preview/issue/save/reprint quote PDFs with translation warnings.
- **Read:** `docs/PRD.md` §8.5, §9; issue command; `design.md`.
- **Create/Change:** document dialog in `src/features/quotes/` + save-as adapter.
- **Depends on:** M2-P3.10, M2-P3.14.
- **Official docs:** Tauri dialog/fs capability docs if plugin used (minimal permissions).
- **Shadcn components:** installed dialog/select/switch/alert/button primitives via MCP.
- **Out of scope:** BC/BL dialog (M3).
- **Done when:** language/template/B&W selectors, missing-translation warning, issue with loading/error, save-as uses returned filename, reprint reads stored PDF.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P3.17 — Implement catalog management service and commands
- **Responsibility:** Expose role-guarded CRUD/archive for categories, materials/variants, operations, and templates/kits.
- **Read:** `docs/PRD.md` §2.1, §8.2; catalog/template repositories; permissions.
- **Create/Change:** `src-tauri/src/services/catalog.rs`; `src-tauri/src/commands/catalog.rs`; generated bindings; tests.
- **Depends on:** M1-P3.6, M1-P3.7, M2-P3.2.
- **Official docs:** command/binding docs per ADR-002.
- **Shadcn components:** none.
- **Out of scope:** UI screens; import; stock.
- **Done when:** Gérant-only create/edit/archive works; archived items remain readable in old quotes; non-Gérant receives authorization error; tests cover both.
- **Checks:** `cargo test`; typecheck after binding regen.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.12 — Build catalog management UI (materials, variants, operations)
- **Responsibility:** Provide Gérant screens to manage materials/variants, categories, and operations.
- **Read:** `docs/PRD.md` §8.2; catalog commands; `design.md`.
- **Create/Change:** `src/features/catalog/` list/form components, hooks, services, schemas; routes.
- **Depends on:** M2-P3.17, M2-P4.1.
- **Official docs:** form/table docs as needed.
- **Shadcn components:** installed table/form/dialog/select/input/button/badge primitives via MCP.
- **Out of scope:** templates/kits builder; import.
- **Done when:** Gérant can create/edit/archive materials with FR/AR names, units/conversion, variants, track-stock/low-stock; manage operations with unit/rate/min; loading/empty/error states present.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P4.13 — Build product template and kit builder UI
- **Responsibility:** Provide Gérant screen to compose product templates and kits from materials and operations.
- **Read:** `docs/PRD.md` §8.2 E2-S3; template commands; `design.md`.
- **Create/Change:** `src/features/catalog/templates/` components/hooks/services/schemas; route.
- **Depends on:** M2-P3.17, M2-P4.12.
- **Official docs:** not needed beyond framework docs.
- **Shadcn components:** installed form/table/dialog/select primitives via MCP.
- **Out of scope:** pricing rule configuration (already P4.5); quote entry.
- **Done when:** Gérant can create/edit templates with BOM rows, operation rows, waste/setup defaults, pricing unit, kit child items; validation errors shown.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M2-P5.1 — Add quote-flow E2E smoke and PDF golden-image tests
- **Responsibility:** Automate quote happy-path and FR/AR/bilingual PDF regression checks.
- **Read:** `docs/PRD.md` §15, AC-14; M2 features.
- **Create/Change:** Playwright E2E spec; golden-image test harness/fixtures on Windows CI.
- **Depends on:** M2-P4.11.
- **Official docs:** Playwright/Tauri E2E docs for installed versions.
- **Shadcn components:** none.
- **Out of scope:** production job/payment flow (M3).
- **Done when:** E2E creates→sends→revises→issues quote; PDF golden images pass on Windows CI with bundled fonts.
- **Checks:** E2E command + golden test command; report results.
- **Docs to update:** dev (`workflows.md`, `architecture.md`).
- **Status:** todo.

### M2-P5.2 — Run M2 verification gate
- **Responsibility:** Confirm quoting milestone exit criteria with evidence.
- **Read:** `references/verification.md`; `PROGRESS.md`; this file.
- **Create/Change:** `PROGRESS.md` + evidence.
- **Depends on:** all M2 tasks.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out of scope:** M3 tasks before gate.
- **Done when:** clean checks pass; AC-4, AC-9, AC-11 issue, AC-14 golden images, role serialization tests verified.
- **Checks:** full verification checklist; paste results.
- **Docs to update:** dev (`PROGRESS.md`).
- **Status:** todo.
