# M4 — Setup & Safety: Task Cards

Milestone objective: production-ready onboarding, starter catalog, import/export, backup/restore, and security hardening.
Depends on M3 verification gate (some data-format groundwork may start earlier). UI uses MCP/CLI shadcn only.

---

### M4-P3.1 — Implement agency settings service and validation
- **Responsibility:** Validate and persist agency settings updates with audit.
- **Read:** `docs/PRD.md` §6.1, §8.1; settings repository; audit service.
- **Create/Change:** `src-tauri/src/services/settings.rs`; commands; tests.
- **Depends on:** M1-P3.2.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** settings UI; logo processing.
- **Done when:** all §6.1 fields validate (rounding step 5000/10000/none, tva bp, doc languages, backup retention) and updates write audit; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.2 — Implement logo upload processing
- **Responsibility:** Resize and re-encode uploaded logos with a size limit.
- **Read:** `docs/PRD.md` §8.1, edge 19; settings service.
- **Create/Change:** `src-tauri/src/services/logo.rs`; tests; schema/field per settings.
- **Depends on:** M4-P3.1.
- **Official docs:** image crate/docs for chosen version.
- **Shadcn components:** none.
- **Out-of-scope:** UI upload widget.
- **Done when:** oversized/odd formats are resized/re-encoded, limit enforced with typed error, valid result stored in settings; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.3 — Implement user management service
- **Responsibility:** Let Gérant create/edit/disable user accounts while preserving history.
- **Read:** `docs/PRD.md` §8.1, edge 15; users repo; auth service; audit.
- **Create/Change:** `src-tauri/src/services/users.rs`; commands; tests.
- **Depends on:** M1-P3.3, M1-P3.4.
- **Official docs:** Argon2id docs.
- **Shadcn components:** none.
- **Out-of-scope:** UI.
- **Done when:** create/edit/disable accounts, roles, language, last-login preserved; disabled accounts cannot authenticate; history remains; audited; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.4 — Implement recovery-code workflow
- **Responsibility:** Generate, confirm, and verify the Gérant recovery code and document lost-both path.
- **Read:** `docs/PRD.md` §5.4, edge 16; auth service; users.
- **Create/Change:** recovery logic in `services/auth.rs`; commands; tests; docs update.
- **Depends on:** M4-P3.3.
- **Official docs:** not needed: local cryptography.
- **Shadcn components:** none.
- **Out-of-scope:** UI display/confirmation (P4.2); backup restore implementation.
- **Done when:** setup returns code shown once, confirmation required before wizard proceeds, hash stored, password reset via valid recovery code works, lost-both path documented; tested.
- **Checks:** `cargo test`; docs link check.
- **Docs to update:** dev (`architecture.md`), user (`troubleshooting.md` when created).
- **Status:** todo.

### M4-P3.5 — Implement auth hardening
- **Responsibility:** Tune Argon2id parameters, add idle auto-lock, and support manual switch-user.
- **Read:** `docs/PRD.md` §5.4; auth service; settings.
- **Create/Change:** auth service/config changes; tests/benchmark note.
- **Depends on:** M4-P3.3, M4-P3.4.
- **Official docs:** Argon2id crate/OWASP docs for chosen version.
- **Shadcn components:** none.
- **Out-of-scope:** PIN quick unlock (not in v1); UI lock overlay.
- **Done when:** parameters measured ≥250 ms on low-end target reference documented; idle timeout setting locks session; switch-user requires credentials; tested.
- **Checks:** `cargo test`; timing measurement recorded.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M4-P3.6 — Add starter catalog data
- **Responsibility:** Define editable starter dataset with placeholder prices flagged for verification.
- **Read:** `docs/PRD.md` §8.1 E1-S2, Q5; catalog schema.
- **Create/Change:** starter catalog data file(s) under `src-tauri/resources/` or embedded data; tests.
- **Depends on:** M1-P3.6.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI; load service.
- **Done when:** starter data covers bâche, vinyl, forex, dibond, flyers, cartes de visite, enseigne simple with FR/AR names, templates, operations, and all prices marked `needs_verification=true`; validation test passes.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.7 — Implement starter catalog load and price-confirm service
- **Responsibility:** Load starter catalog and confirm/override each flagged price with audit.
- **Read:** `docs/PRD.md` §8.1 E1-S2, Q5; starter data; catalog services.
- **Create/Change:** `src-tauri/src/services/starter_catalog.rs`; commands; tests.
- **Depends on:** M4-P3.6, M2-P3.17.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI; import wizard.
- **Done when:** load creates catalog in one txn; confirm price clears flag and audits; edit price marks confirmed; re-load idempotent/guarded; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.8 — Enforce unverified-price blocking
- **Responsibility:** Block sending/issuing quotes that use unverified prices unless setting disables it.
- **Read:** `docs/PRD.md` §6.1, §17.1, §17.2; issue service; settings.
- **Create/Change:** check in `services/document_issue.rs` / quote send workflow; tests.
- **Depends on:** M4-P3.7, M2-P3.14.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI banner (P4.5).
- **Done when:** with default setting, send/issue fails with typed error listing unverified items; disabling setting allows; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.9 — Implement demo data enable/wipe service (P1)
- **Responsibility:** Insert or wipe demo data in one controlled operation.
- **Read:** `docs/PRD.md` §8.1 E1-S4; services for catalog/clients/quotes.
- **Create/Change:** `src-tauri/src/services/demo_data.rs`; commands; tests.
- **Depends on:** M4-P3.1.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI.
- **Done when:** enabling populates tagged demo records; wiping removes only demo records with confirmation/audit; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.10 — Implement import number parser
- **Responsibility:** Parse DZ-formatted price/quantity strings into centimes with ambiguity detection.
- **Read:** `docs/PRD.md` §11, AC-15; `core/src/rounding.rs`.
- **Create/Change:** `core/src/import_numbers.rs` or `src/lib/import`? Backend Rust per architecture; tests.
- **Depends on:** —
- **Official docs:** not needed: PRD formats.
- **Shadcn components:** none.
- **Out-of-scope:** CSV/XLSX reading; UI.
- **Done when:** accepts `12500`, `12 500`, `12.500,50`, `12,500.50`, optional DA/د.ج; `12.500,50 DA` → 1 250 050 c; ambiguous inputs flagged for confirmation; tested.
- **Checks:** `cargo test`; AC-15 parser test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.11 — Implement CSV/XLSX import reader
- **Responsibility:** Read CSV/XLSX files with encoding detection/override and saved header mapping.
- **Read:** `docs/PRD.md` §11; schema `import_batches`; parser.
- **Create/Change:** `src-tauri/src/services/import_reader.rs`; tests/fixtures.
- **Depends on:** M4-P3.10.
- **Official docs:** chosen CSV/XLSX crate docs for installed versions.
- **Shadcn components:** none.
- **Out-of-scope:** validation rules; commit; UI.
- **Done when:** UTF-8 and Windows-1256 detected with user override, XLSX first sheet read, Arabic/French headers normalized, column mappings persisted per import kind; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.12 — Implement import preview/validation pipeline
- **Responsibility:** Validate parsed rows into valid/warning/error classifications without writing data.
- **Read:** `docs/PRD.md` §11, AC-15; import reader.
- **Create/Change:** `src-tauri/src/services/import_preview.rs`; commands; tests.
- **Depends on:** M4-P3.11.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** commit; UI.
- **Done when:** preview returns valid/warning/error rows, downloadable error CSV content, ambiguity prompts, no DB writes; tested with Windows-1256 fixture.
- **Checks:** `cargo test`; AC-15 preview test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.13 — Implement import commit transaction
- **Responsibility:** Commit confirmed import rows atomically or skipping invalid rows.
- **Read:** `docs/PRD.md` §11; preview; catalog/clients/stock repos.
- **Create/Change:** `src-tauri/src/services/import_commit.rs`; commands; tests.
- **Depends on:** M4-P3.12.
- **Official docs:** SQLite txn docs.
- **Shadcn components:** none.
- **Out-of-scope:** UI; opening-stock-specific adapter.
- **Done when:** atomic vs skip-invalid choice works, duplicate policy skip/update/create for materials, `import_batches` saved, failures roll back; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.14 — Implement import adapters for materials, clients, opening stock
- **Responsibility:** Map validated rows into dataset-specific import operations and opening-stock cost rules.
- **Read:** `docs/PRD.md` §8.1 E1-S3, §11; import commit; catalog/client services.
- **Create/Change:** `src-tauri/src/services/import_adapters.rs`; tests.
- **Depends on:** M4-P3.13, M2-P3.2.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI; XLSX formulas.
- **Done when:** materials, clients, and opening stock imports work with duplicate matching normalized name+variant and opening-stock cost defaulting to last purchase cost or requiring input (never silent zero); tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.15 — Implement CSV export service
- **Responsibility:** Export supported datasets as role-safe UTF-8-with-BOM CSV.
- **Read:** `docs/PRD.md` §2.1, §8.10, §11; repositories/services.
- **Create/Change:** `src-tauri/src/services/export.rs`; commands; tests.
- **Depends on:** M1-P3.5.
- **Official docs:** csv crate docs if used.
- **Shadcn components:** none.
- **Out-of-scope:** UI buttons.
- **Done when:** exports catalog, clients, stock (levels/lots Gérant only), devis list, payments, audit log with UTF-8 BOM; role filtering excludes cost data for non-Gérant; tested.
- **Checks:** `cargo test`; BOM byte check.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.16 — Implement `.pdbak` backup archive
- **Responsibility:** Create validated single-file backup archives with optional password encryption.
- **Read:** `docs/PRD.md` §5.3; schema; document store.
- **Create/Change:** `src-tauri/src/services/backup_archive.rs`; tests.
- **Depends on:** M1-P3.1, M2-P3.9.
- **Official docs:** archive/encryption crate docs for chosen versions.
- **Shadcn components:** none.
- **Out-of-scope:** scheduling/triggers; restore service; UI.
- **Done when:** archive contains DB snapshot, issued PDFs, manifest, checksum; checksum validation detects corruption; optional password encryption works; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M4-P3.17 — Implement automatic backup triggers
- **Responsibility:** Schedule and throttle automatic local backups with retention and folder settings.
- **Read:** `docs/PRD.md` §5.3, §6.1; backup archive; settings.
- **Create/Change:** `src-tauri/src/services/backup_scheduler.rs`; tests.
- **Depends on:** M4-P3.16, M4-P3.1.
- **Official docs:** chosen scheduling/async runtime docs.
- **Shadcn components:** none.
- **Out-of-scope:** restore; UI status.
- **Done when:** backup runs on close (throttled), daily schedule, configurable folder, keeps last 14 by default; failures surface actionable error; tested with mocked clock.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.18 — Implement restore service
- **Responsibility:** Validate and restore `.pdbak` backups with safeguards and numbering protection.
- **Read:** `docs/PRD.md` §5.3, AC-11, edge 18; numbering; backup archive.
- **Create/Change:** `src-tauri/src/services/restore.rs`; commands; tests.
- **Depends on:** M4-P3.16, M1-P3.11.
- **Official docs:** not needed: project logic.
- **Shadcn components:** none.
- **Out-of-scope:** UI confirmation/warnings (P4.8).
- **Done when:** validates checksum + schema version, returns backup date/counts, requires Gérant confirm, warns on older data, sets numbering `next=max(restored,sidecar)`, reports gaps; tested including older backup.
- **Checks:** `cargo test`; AC-11 restore test.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M4-P3.19 — Wire startup migration safety
- **Responsibility:** Take a pre-migration backup and restore it automatically on migration failure.
- **Read:** `docs/PRD.md` §5.2, AC-13; migration runner; backup helper.
- **Create/Change:** startup integration in `src-tauri/src/` + actionable error payload; tests.
- **Depends on:** M0-P3.14, M0-P3.13.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI error screen (P4.1/app startup).
- **Done when:** migration triggers backup, failure restores previous schema, returns actionable error details; tested.
- **Checks:** `cargo test`; AC-13 integration test.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M4-P3.20 — Implement audit log query service
- **Responsibility:** Query audit entries by user/entity/date and expose chain verification.
- **Read:** `docs/PRD.md` §8.10 E10-S3, AC-16; audit repository/service.
- **Create/Change:** `services/audit_query.rs`; commands; tests.
- **Depends on:** M1-P3.10.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI viewer.
- **Done when:** Gérant-only filtered queries and chain-verify command return structured results; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P3.21 — Harden Tauri command authorization and capabilities
- **Responsibility:** Enforce role checks on every command and minimize Tauri capabilities/CSP.
- **Read:** `docs/PRD.md` §5.4, AC-3; all commands; capabilities.
- **Create/Change:** command guards/DTO mapping; capability/CSP audit; tests; docs.
- **Depends on:** M1-P3.5, M0-P3.21.
- **Official docs:** Tauri security/capability docs for installed version.
- **Shadcn components:** none.
- **Out-of-scope:** new features.
- **Done when:** every command is classified by required capability, unauthorized calls fail, capability files grant no shell/arbitrary FS/network, CSP strict; audit report recorded.
- **Checks:** `cargo test`; capability file review; runtime smoke.
- **Docs to update:** dev (`architecture.md`, `workflows.md`).
- **Status:** todo.

### M4-P4.1 — Build first-run wizard UI
- **Responsibility:** Deliver the 6-step first-launch setup experience.
- **Read:** `docs/PRD.md` §8.1 E1-S1; settings/users/starter/opening-stock commands; `design.md`.
- **Create/Change:** `src/features/onboarding/` components/hooks/services/schemas; route.
- **Depends on:** M4-P3.1, M4-P3.3, M4-P3.4, M4-P3.7.
- **Official docs:** framework docs.
- **Shadcn components:** installed wizard/form/dialog/select/button/card primitives via MCP.
- **Out-of-scope:** demo data wipe.
- **Done when:** wizard covers 6 steps, validates each, shows recovery code once with confirmation, supports starter/import/empty catalog, opening stock, guided first devis with sample client; resumable/complete state.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.2 — Build auth UI extras
- **Responsibility:** Add recovery-code confirm/recovery, switch user, idle lock, and lost-password guidance.
- **Read:** `docs/PRD.md` §5.4, edge 16; auth hardening/recovery commands; `design.md`.
- **Create/Change:** components in `src/features/auth/`.
- **Depends on:** M4-P3.4, M4-P3.5, M2-P4.3.
- **Official docs:** framework docs.
- **Shadcn components:** installed dialog/form/alert/button primitives via MCP.
- **Out-of-scope:** PIN quick unlock.
- **Done when:** recovery code confirmation gate, password reset flow, switch-user dialog, idle lock overlay, lost-both instructions link; states handled.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.3 — Build user management UI
- **Responsibility:** Deliver Gérant screens for creating/editing/disabling users.
- **Read:** `docs/PRD.md` §8.1; users commands; `design.md`.
- **Create/Change:** `src/features/users/` components/hooks/services/schemas; route.
- **Depends on:** M4-P3.3, M2-P4.2.
- **Official docs:** framework docs.
- **Shadcn components:** installed table/form/dialog/select/badge primitives via MCP.
- **Out-of-scope:** custom roles.
- **Done when:** CRUD/disable with role/language, confirmations, errors/states; history preserved; Gérant-only routing.
- **Checks:** typecheck/lint/test/build.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.4 — Build agency settings UI
- **Responsibility:** Deliver settings screen covering identity, defaults, tax display, and backup options.
- **Read:** `docs/PRD.md` §6.1, §8.1, §9.5; settings commands; `design.md`.
- **Create/Change:** `src/features/settings/` components/hooks/services/schemas; route.
- **Depends on:** M4-P3.1, M4-P3.2, M4-P3.17.
- **Official docs:** framework docs.
- **Shadcn components:** installed form/tabs/select/switch/input/button primitives via MCP.
- **Out-of-scope:** user management; backup execution UI (P4.8).
- **Done when:** all §6.1 settings editable by Gérant incl. logo upload with size error, doc language, rounding, min charges, margin floor, TVA toggle/rate, price entry mode, block unverified, payment/footer text, backup folder/retention.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.5 — Build starter catalog onboarding UI
- **Responsibility:** Let Gérant browse/confirm/edit starter catalog items and prices.
- **Read:** `docs/PRD.md` §8.1 E1-S2, §12; starter catalog commands; `design.md`.
- **Create/Change:** starter-catalog components in `src/features/catalog/`.
- **Depends on:** M4-P3.7, M2-P4.12.
- **Official docs:** framework docs.
- **Shadcn components:** installed table/badge/dialog/form/button primitives via MCP.
- **Out-of-scope:** catalog CRUD (already built).
- **Done when:** "à vérifier" badges shown, confirm/edit price audits and clears flag, unverified warning surfaced in quote flow.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.6 — Build import wizard UI
- **Responsibility:** Deliver import workflows for materials, clients, and opening stock with preview and error download.
- **Read:** `docs/PRD.md` §11; import commands; `design.md`.
- **Create/Change:** `src/features/import/` components/hooks/services/schemas; route.
- **Depends on:** M4-P3.14, M2-P4.12.
- **Official docs:** file dialog plugin docs if used.
- **Shadcn components:** installed dialog/steps/table/select/alert/button primitives via MCP.
- **Out-of-scope:** export UI.
- **Done when:** choose file/kind, encoding override, column mapping, duplicate/atomic choice, preview counts/rows, ambiguity prompt, error CSV download, commit result; no write before confirm.
- **Checks:** typecheck/lint/test/build; runtime smoke with Windows-1256 fixture.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.7 — Build export actions UI
- **Responsibility:** Expose CSV export actions in relevant screens with role-aware availability.
- **Read:** `docs/PRD.md` §8.10 E10-S2, §11; export commands; `design.md`.
- **Create/Change:** export buttons/dialogs in relevant feature folders + shared `src/components/`.
- **Depends on:** M4-P3.15, M2-P4.2.
- **Official docs:** save dialog docs if applicable.
- **Shadcn components:** installed button/dropdown/dialog primitives via MCP.
- **Out-of-scope:** new export formats.
- **Done when:** each dataset can be exported, filename/default BOM handled, non-Gérant cannot see cost-bearing exports.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.8 — Build backup/restore UI
- **Responsibility:** Provide backup status/export and guarded restore confirmation UI.
- **Read:** `docs/PRD.md` §5.3, §12; backup/restore commands; `design.md`.
- **Create/Change:** `src/features/backup/` components/hooks/services; route.
- **Depends on:** M4-P3.16–P3.18, M2-P4.2.
- **Official docs:** save/open dialog docs if applicable.
- **Shadcn components:** installed card/dialog/alert/button/form primitives via MCP.
- **Out-of-scope:** scheduling engine already done.
- **Done when:** manual export, backup age/status, restore details (date/counts), older-data strong warning, Gérant confirmation, password prompt if encrypted, success/error feedback, restart/reload prompt.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.9 — Build audit log viewer UI
- **Responsibility:** Deliver Gérant audit log browsing with filters and chain verification.
- **Read:** `docs/PRD.md` §8.10 E10-S3, AC-16; audit query commands; `design.md`.
- **Create/Change:** `src/features/audit/` components/hooks/services; route.
- **Depends on:** M4-P3.20, M2-P4.2.
- **Official docs:** framework docs.
- **Shadcn components:** installed table/select/input/date/button/badge primitives via MCP.
- **Out-of-scope:** editing audit rows.
- **Done when:** filters by user/entity/date, paginated/list view, verify button shows pass/fail and failing row; states handled.
- **Checks:** typecheck/lint/test/build.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P4.10 — Build demo data toggle/wipe UI (P1)
- **Responsibility:** Expose demo data enable and one-click wipe with confirmation.
- **Read:** `docs/PRD.md` §8.1 E1-S4; demo service; `design.md`.
- **Create/Change:** demo controls in `src/features/settings/` or `onboarding/`.
- **Depends on:** M4-P3.9, M4-P4.4.
- **Official docs:** not needed.
- **Shadcn components:** installed switch/dialog/alert/button primitives via MCP.
- **Out-of-scope:** seeded data editing.
- **Done when:** toggle enable, wipe requires confirmation, result feedback, affected data refreshed.
- **Checks:** typecheck/lint/test/build.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P5.1 — Add migration upgrade fixture tests
- **Responsibility:** Prove every migration upgrades from every prior schema fixture.
- **Read:** `docs/PRD.md` §15; `db/src/migrations.rs`; fixtures.
- **Create/Change:** `db/tests/migrations/` fixtures + tests.
- **Depends on:** M4-P3.19.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI.
- **Done when:** fixture DBs for each prior version upgrade cleanly and schema assertions pass; checksum mismatches fail.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M4-P5.2 — Add full per-role serialization permission suite
- **Responsibility:** Serialize every command/DTO per role and assert forbidden fields absent.
- **Read:** `docs/PRD.md` §2.1, AC-3; all commands.
- **Create/Change:** permission serialization test suite + fixtures.
- **Depends on:** M2–M4 commands.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** UI tests replacing serialization tests.
- **Done when:** Commercial/Opérateur payloads across quotes/materials/jobs/stock never contain cost/margin/purchase-cost fields; Gérant does; suite passes.
- **Checks:** `cargo test`; report coverage of commands.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M4-P5.3 — Add import/export, backup/restore, wizard E2E tests
- **Responsibility:** E2E-cover onboarding, import preview, export, backup/restore and numbering protection.
- **Read:** `docs/PRD.md` §15, AC-11, AC-13, AC-15; M4 UI.
- **Create/Change:** Playwright E2E specs.
- **Depends on:** M4-P4.1–P4.10.
- **Official docs:** Playwright/Tauri E2E docs.
- **Shadcn components:** none.
- **Out-of-scope:** pilot testing.
- **Done when:** E2E passes for wizard-to-first-devis, Windows-1256 import preview + commit, export, backup→restore older backup with numbering protection.
- **Checks:** E2E command; report results.
- **Docs to update:** dev (`workflows.md`).
- **Status:** todo.

### M4-P5.4 — Run M4 verification gate
- **Responsibility:** Confirm M4 exit criteria and security hardening with evidence.
- **Read:** `references/verification.md`; `PROGRESS.md`; this file.
- **Create/Change:** `PROGRESS.md` + evidence.
- **Depends on:** all M4 tasks.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** M5 pilot tasks before gate.
- **Done when:** clean checks; AC-3, AC-11 restore, AC-13, AC-15 verified; security capability audit clean.
- **Checks:** full verification checklist; paste results.
- **Docs to update:** dev (`PROGRESS.md`).
- **Status:** todo.
