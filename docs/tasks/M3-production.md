# M3 — Production: Task Cards

Milestone objective: accepted devis → job → stock deduction → deliveries → payments, with dashboard and reports.
Depends on M2 verification gate. Execute one card per turn. UI tasks use MCP/CLI shadcn only.

---

### M3-P3.1 — Implement accept-devis transaction
- **Responsibility:** Accept a quote by creating its job, BC number, and snapshot in one transaction.
- **Read:** `docs/PRD.md` §6.3–6.4, §8.5 E5-S5, §8.6 E6-S1, AC-12; quotes service; numbering.
- **Create/Change:** `src-tauri/src/services/job_accept.rs`; commands; tests.
- **Depends on:** M2-P3.5, M1-P3.11.
- **Official docs:** SQLite transaction docs for chosen library.
- **Shadcn components:** none.
- **Out of scope:** job UI; delivery; stock deduction.
- **Done when:** quote marked accepted and job (BC-YYYY-NNNN) linked to accepted revision created atomically; stock-shortage warning returned without blocking; rollback leaves nothing; tested.
- **Checks:** `cargo test`; all-or-nothing rollback test.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M3-P3.2 — Implement job status pipeline service
- **Responsibility:** Enforce job status transitions, role permissions, auditing, and scheduling fields.
- **Read:** `docs/PRD.md` §2.1, §8.6 E6-S2/S3; jobs repo/schema; audit service.
- **Create/Change:** `src-tauri/src/services/jobs.rs`; `db/src/repositories/jobs.rs`; commands; tests.
- **Depends on:** M3-P3.1.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** stock deduction; cancellations reversal (separate card); UI.
- **Done when:** `a_faire → en_production → pret → livre` and `annule` before `livre` enforce role rules, write audit rows, support due date/priority, list sorted by due date with filters; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.3 — Implement apply-revision-to-job service
- **Responsibility:** Apply a newer quote revision to an existing job with confirmation and delivered-qty locking.
- **Read:** `docs/PRD.md` §6.4, §8.6 E6-S6, edge 21; jobs service; revision diff; deliveries schema.
- **Create/Change:** service/command in `services/jobs.rs` or `services/job_revisions.rs`; tests.
- **Depends on:** M3-P3.1, M2-P3.6.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** UI diff dialog (P4.9).
- **Done when:** returns diff, requires explicit confirm, keeps delivered quantities locked, updates remainder, audits; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.4 — Implement job-start stock deduction
- **Responsibility:** Deduct estimated stock when a job starts production.
- **Read:** `docs/PRD.md` §7.6, Q4, AC-8; job status; stock consume service; job_consumption table.
- **Create/Change:** `src-tauri/src/services/job_stock.rs`; tests.
- **Depends on:** M3-P3.2, M1-P3.22.
- **Official docs:** SQLite txn docs.
- **Shadcn components:** none.
- **Out of scope:** actual logging; cancellation; UI.
- **Done when:** `a_faire → en_production` calls FIFO consumption creating `consume_estimated` and job_consumption rows; supports optional completion-timing setting; negative stock warning propagates; track_stock=false skipped; tested; idempotent against double start.
- **Checks:** `cargo test`; AC-8 test.
- **Docs to update:** dev (`architecture.md`).
- **Status:** todo.

### M3-P3.5 — Implement operator actual/waste logging service
- **Responsibility:** Record actual consumption/waste and variance from estimated for a job.
- **Read:** `docs/PRD.md` §7.6, AC-6, edge 8; job_consumption; stock service.
- **Create/Change:** `src-tauri/src/services/job_actuals.rs`; commands; tests.
- **Depends on:** M3-P3.4, M1-P3.25.
- **Official docs:** not needed: PRD logic.
- **Shadcn components:** none.
- **Out of scope:** UI; cancellation reversal.
- **Done when:** operator/Gérant logs `actual_qty_m` and `waste_qty_m` with reason (list or free text), delta movements posted, one-tap "as estimated" available, variance stored, role checks enforced; tested (AC-6).
- **Checks:** `cargo test`; AC-6 test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.6 — Wire cancellation reversal into job status
- **Responsibility:** Reverse estimated movements on cancellation while keeping logged actual/waste.
- **Read:** `docs/PRD.md` §7.6, AC-7; M3-P3.2; M1-P3.26.
- **Create/Change:** cancellation path in `services/jobs.rs`; commands; tests.
- **Depends on:** M3-P3.2, M1-P3.26.
- **Official docs:** not needed: PRD rule.
- **Shadcn components:** none.
- **Out of scope:** UI confirm dialog (P4.1).
- **Done when:** cancelling job reverses only estimated quantities, keeps actual/waste, audits reason; tested AC-7.
- **Checks:** `cargo test`; AC-7 test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.7 — Implement delivery service
- **Responsibility:** Create partial deliveries, assign BL numbers, and auto-complete the job when fully delivered.
- **Read:** `docs/PRD.md` §6.3, §8.6 E6-S5, edge 21; jobs; numbering; deliveries schema.
- **Create/Change:** `src-tauri/src/services/deliveries.rs`; commands; tests.
- **Depends on:** M3-P3.1, M1-P3.11.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** BL PDF (P3.13); UI.
- **Done when:** partial deliveries record lines, lock delivered quantities, BL number assigned per year in same transaction, job becomes `livre` when all quantities delivered; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.8 — Implement payments service
- **Responsibility:** Record and void payments with reason and compute remaining balance.
- **Read:** `docs/PRD.md` §6.3, §8.8, AC-10; jobs; totals.
- **Create/Change:** `src-tauri/src/services/payments.rs`; `db/src/repositories/payments.rs`; commands; tests.
- **Depends on:** M3-P3.1, M1-P3.21.
- **Official docs:** not needed: PRD rules.
- **Shadcn components:** none.
- **Out of scope:** invoicing/accounting (non-goal); UI.
- **Done when:** positive payment entries, void keeps row with reason+timestamp, reste recomputed excluding voided, paid-in-full flag, external invoicing flag/ref; tested AC-10.
- **Checks:** `cargo test`; AC-10 test.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.9 — Implement job estimated/actual margin and variance queries
- **Responsibility:** Return job variance and margins to Gérant-only consumers.
- **Read:** `docs/PRD.md` §7.7, AC-6; stock moves; margin service.
- **Create/Change:** query functions in `services/jobs.rs` + role DTOs; tests.
- **Depends on:** M3-P3.5, M1-P3.27.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out of scope:** UI display; reports aggregation.
- **Done when:** query returns estimated/actual margin bp and cost variance; Commercial/Opérateur payload omits them; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.10 — Implement stock purchase receipt service
- **Responsibility:** Record stock purchases with lots, last-cost update, and negative-lot reconciliation.
- **Read:** `docs/PRD.md` §8.7 E7-S1, AC-8; M1 purchase service.
- **Create/Change:** command/service wrapper around M1 purchase service + role guard + tests.
- **Depends on:** M1-P3.23.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out of scope:** purchase UI.
- **Done when:** Gérant-only command records date/supplier text/qty/unit cost, creates lots and reconciles negative first; audited; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.11 — Implement stock adjustment service and movement history commands
- **Responsibility:** Expose role-guarded stock adjustments and movement history.
- **Read:** `docs/PRD.md` §8.7 E7-S2; M1 adjustment service; permissions.
- **Create/Change:** commands in `commands/stock.rs` + queries; tests.
- **Depends on:** M1-P3.24.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out of scope:** UI.
- **Done when:** Gérant adjustments (count/damage) with reason; history ordered per variant; role checks; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.12 — Implement stock level, low-stock, and valuation queries
- **Responsibility:** Provide role-aware stock levels, low-stock list, and Gérant valuation report.
- **Read:** `docs/PRD.md` §8.7 E7-S3/S4; stock repos; role DTO mapping.
- **Create/Change:** `services/stock_queries.rs`; commands; tests.
- **Depends on:** M3-P3.10, M3-P3.11.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out of scope:** dashboard UI.
- **Done when:** levels return without cost for Commercial/Opérateur; Gérant gets lot valuation; low-stock respects threshold and track_stock; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.13 — Implement BC/BL PDF rendering and issue flow
- **Responsibility:** Generate and issue write-once BC/BL documents using shared PDF infrastructure.
- **Read:** `docs/PRD.md` §9, §8.6, §8.8; PDF service; numbering; document store.
- **Create/Change:** BC/BL templates/renderers in `services/pdf/`; issue service extension; tests.
- **Depends on:** M3-P3.1, M3-P3.7, M2-P3.10, M2-P3.14.
- **Official docs:** PDF engine docs for chosen version.
- **Shadcn components:** none.
- **Out of scope:** UI print dialog; delivery creation flow already done.
- **Done when:** BC/BL numbers assigned at issue in txn, deposit/reste amounts and amount-in-words included (reste on BC/BL), FR/AR/bilingual, B&W/templates supported, write-once reprint by hash; tested/golden images.
- **Checks:** `cargo test`; PDF golden tests.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.14 — Implement dashboard queries
- **Responsibility:** Supply the minimal dashboards for Gérant and Commercial.
- **Read:** `docs/PRD.md` §3; quotes, jobs, stock, payments services.
- **Create/Change:** `services/dashboard.rs`; commands; tests.
- **Depends on:** M3-P3.2, M3-P3.8, M3-P3.12.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out of scope:** charts (not required); UI.
- **Done when:** returns quotes awaiting reply, jobs due soon/overdue, low-stock materials, outstanding reste; Gérant also gets margin summary; role-aware; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.15 — Implement margin report queries
- **Responsibility:** Provide Gérant-only margin reporting over quotes/jobs.
- **Read:** `docs/PRD.md` §2.1, §7.7; margin services.
- **Create/Change:** `services/reports.rs`; commands; tests.
- **Depends on:** M3-P3.9.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out of scope:** UI; accounting export.
- **Done when:** report aggregates estimated/actual margins with role guard and tests.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P3.16 — Implement client detail query (P1)
- **Responsibility:** Return a client's quotes, jobs, payments, and outstanding balance.
- **Read:** `docs/PRD.md` §8.4 E4-S3; clients/quotes/jobs/payments.
- **Create/Change:** query in clients service/commands; tests.
- **Depends on:** M3-P3.1, M3-P3.8, M2-P3.1.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out of scope:** client UI page (P4.10).
- **Done when:** query returns role-filtered lists and computed outstanding balance; tested.
- **Checks:** `cargo test`.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.1 — Build jobs list and detail page
- **Responsibility:** Deliver job browsing with role-gated status actions, due dates, priority, and filters.
- **Read:** `docs/PRD.md` §8.6; jobs commands; `design.md`.
- **Create/Change:** `src/features/jobs/` list/detail components/hooks/services/schemas; routes.
- **Depends on:** M3-P3.2, M2-P4.2.
- **Official docs:** framework docs as needed.
- **Shadcn components:** installed table/select/badge/dialog/button primitives via MCP.
- **Out of scope:** operator board; consumption; deliveries.
- **Done when:** list sorts by due date, filters status/client, detail shows BC/revision/status and role-allowed transitions (cancel needs confirm+reason).
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.2 — Build operator "Mes travaux" board
- **Responsibility:** Provide operators a simplified job board with no prices.
- **Read:** `docs/PRD.md` §2.1, §12; jobs commands; `design.md`.
- **Create/Change:** `src/features/jobs/operator/` components/hooks/services; route.
- **Depends on:** M3-P3.2, M2-P4.2.
- **Official docs:** framework docs.
- **Shadcn components:** installed card/badge/tabs/button primitives via MCP.
- **Out of scope:** pricing/cost data; admin job actions.
- **Done when:** Opérateur sees assigned/all jobs in simple board with allowed transitions and logging access; no price/cost fields in payload or UI.
- **Checks:** typecheck/lint/test/build; role smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.3 — Build consumption/waste logging UI
- **Responsibility:** Let operator/Gérant log actual consumption and waste with reasons.
- **Read:** `docs/PRD.md` §7.6, §8.6 E6-S4, §12; actuals commands; `design.md`.
- **Create/Change:** `src/features/production/` logging components/hooks/services/schemas.
- **Depends on:** M3-P3.5, M3-P3.9.
- **Official docs:** not needed beyond framework.
- **Shadcn components:** installed form/input/select/textarea/dialog/alert/badge primitives via MCP.
- **Out-of-scope:** stock purchasing.
- **Done when:** list of job materials with estimated qty, actual/waste inputs, reason list/free text, one-tap as-estimated, warnings, Gérant-only variance display; loading/empty/error states.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.4 — Build deliveries UI
- **Responsibility:** Let users create partial deliveries and preview/save BL documents.
- **Read:** `docs/PRD.md` §8.6 E6-S5; deliveries + BC/BL commands; `design.md`.
- **Create/Change:** `src/features/deliveries/` components/hooks/services/schemas; route.
- **Depends on:** M3-P3.7, M3-P3.13.
- **Official docs:** not needed.
- **Shadcn components:** installed dialog/form/table/button/select primitives via MCP.
- **Out of scope:** payment recording.
- **Done when:** partial delivery lines respect delivered locks, BL issued once, preview/save works, job auto-updates to Livré when complete.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.5 — Build payments UI
- **Responsibility:** Let users add/void payments and see reste and paid status.
- **Read:** `docs/PRD.md` §8.8, AC-10, §12; payments commands; `design.md`.
- **Create/Change:** `src/features/payments/` components/hooks/services/schemas.
- **Depends on:** M3-P3.8, M3-P4.1.
- **Official docs:** not needed.
- **Shadcn components:** installed dialog/form/table/alert/button primitives via MCP.
- **Out of scope:** external accounting integration.
- **Done when:** add payment (amount/date/method/note), void requires confirmation+reason, reste updates, voided rows remain visible, paid-in-full indicator.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.6 — Build stock management UI
- **Responsibility:** Provide Gérant stock purchasing/adjustment/history and all-role level views.
- **Read:** `docs/PRD.md` §8.7; stock commands; `design.md`.
- **Create/Change:** `src/features/stock/` components/hooks/services/schemas; routes.
- **Depends on:** M3-P3.10–P3.12, M2-P4.2.
- **Official docs:** not needed.
- **Shadcn components:** installed table/form/dialog/select/input/badge primitives via MCP.
- **Out of scope:** supplier module; remnant tracking (non-goals).
- **Done when:** purchases entry, adjustments with reason, movement history per variant, low-stock list, cost fields hidden for non-Gérant; loading/empty/error states.
- **Checks:** typecheck/lint/test/build; runtime role check.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.7 — Build dashboard UI
- **Responsibility:** Render the minimal role-aware dashboard.
- **Read:** `docs/PRD.md` §3; dashboard commands; `design.md`.
- **Create/Change:** `src/features/dashboard/` components/hooks/services; home route.
- **Depends on:** M3-P3.14, M2-P4.2.
- **Official docs:** not needed.
- **Shadcn components:** installed card/table/badge/empty primitives via MCP.
- **Out of scope:** charts (not required).
- **Done when:** cards show quotes awaiting reply, jobs due/overdue, low stock, outstanding reste, and Gérant margin summary; loading/empty/error states.
- **Checks:** typecheck/lint/test/build; runtime smoke for both roles.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.8 — Build reports UI
- **Responsibility:** Provide Gérant-only margin and stock valuation report screens.
- **Read:** `docs/PRD.md` §2.1, §3; reports/stock valuation commands; `design.md`.
- **Create/Change:** `src/features/reports/` components/hooks/services; routes.
- **Depends on:** M3-P3.12, M3-P3.15, M2-P4.2.
- **Official docs:** not needed.
- **Shadcn components:** installed table/card/button primitives via MCP.
- **Out of scope:** CSV export (M4).
- **Done when:** Gérant views margin report and stock valuation; Commercial/Opérateur are denied; states handled.
- **Checks:** typecheck/lint/test/build; runtime role check.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.9 — Build apply-revision-to-job UI
- **Responsibility:** Show revision diff and require confirmation before applying to a job.
- **Read:** `docs/PRD.md` §8.6 E6-S6; revision-apply commands; `design.md`.
- **Create/Change:** apply-revision dialog in `src/features/jobs/`.
- **Depends on:** M3-P3.3, M3-P4.1.
- **Official docs:** not needed.
- **Shadcn components:** installed dialog/table/alert/button primitives via MCP.
- **Out of scope:** quote revision creation (M2).
- **Done when:** diff displays changes, delivered locks explained, confirm required, errors shown, job reloads updated remainder.
- **Checks:** typecheck/lint/test/build.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.10 — Build client detail page (P1)
- **Responsibility:** Show a client's quotes, jobs, payments, and outstanding balance.
- **Read:** `docs/PRD.md` §8.4 E4-S3; client detail command; `design.md`.
- **Create/Change:** `src/features/clients/detail/` components/hooks; route.
- **Depends on:** M3-P3.16, M2-P4.4.
- **Official docs:** not needed.
- **Shadcn components:** installed table/tabs/card primitives via MCP.
- **Out of scope:** client merge.
- **Done when:** tabs/lists load per role with outstanding balance and states handled.
- **Checks:** typecheck/lint/test/build.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P4.11 — Build BC/BL save and print actions
- **Responsibility:** Let users preview, issue, save, and reprint BC/BL documents.
- **Read:** `docs/PRD.md` §9; BC/BL issue commands; `design.md`.
- **Create/Change:** document dialog component in `src/features/documents/`.
- **Depends on:** M3-P3.13, M2-P4.11.
- **Official docs:** Tauri dialog/fs permissions docs if applicable.
- **Shadcn components:** installed dialog/select/switch/button primitives via MCP.
- **Out-of-scope:** document template designer (non-goal).
- **Done when:** language/template/B&W selectors, save-as filename convention, reprint opens stored PDF and verifies hash; states handled.
- **Checks:** typecheck/lint/test/build; runtime smoke.
- **Docs to update:** dev/none.
- **Status:** todo.

### M3-P5.1 — Add accept-devis crash-safety and soak tests
- **Responsibility:** Prove atomicity under process kill and repeated writes.
- **Read:** `docs/PRD.md` AC-12, §15; M3-P3.1, M3-P3.4.
- **Create/Change:** DB-layer crash/soak tests (`db/tests/crash_safety.rs` + harness).
- **Depends on:** M3-P3.1, M3-P3.4.
- **Official docs:** chosen SQLite library backup/transaction docs.
- **Shadcn components:** none.
- **Out-of-scope:** UI E2E.
- **Done when:** randomized kill-during-write test confirms all-or-nothing accept-devis/job-start outcomes; test deterministic in CI with documented seed.
- **Checks:** `cargo test`; report seeds/results.
- **Docs to update:** dev (`workflows.md`).
- **Status:** todo.

### M3-P5.2 — Add production-flow E2E test
- **Responsibility:** Automate full devis → job → production → delivery → payment flow.
- **Read:** `docs/PRD.md` §15; M3 UI; E2E harness.
- **Create/Change:** Playwright E2E spec.
- **Depends on:** M3-P4.1–P4.11.
- **Official docs:** Playwright/Tauri E2E docs.
- **Shadcn components:** none.
- **Out-of-scope:** backup/restore E2E (M4).
- **Done when:** E2E passes and asserts Opérateur UI exposes no prices.
- **Checks:** E2E command; report output.
- **Docs to update:** dev (`workflows.md`).
- **Status:** todo.

### M3-P5.3 — Run M3 verification gate
- **Responsibility:** Confirm production milestone exit criteria with evidence.
- **Read:** `references/verification.md`; `PROGRESS.md`; this file.
- **Create/Change:** `PROGRESS.md` + evidence.
- **Depends on:** all M3 tasks.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** M4 tasks before gate.
- **Done when:** clean checks; AC-5–AC-10; AC-12 crash tests; role checks all pass.
- **Checks:** full verification checklist; paste results.
- **Docs to update:** dev (`PROGRESS.md`).
- **Status:** todo.
