# M0 — Spikes: Task Cards

Milestone objective: de-risk foundations before committing to architecture choices.
Status: all cards `todo`. Use `references/task-card.md` fields; execute one card per turn.

---

### M0-P1.1 — Create `docs/dev/PROGRESS.md`
- **Responsibility:** Initialize the project progress tracker with the agreed milestone plan.
- **Read:** `.agents/skills/tauri-nextjs-shadcn-architect/SKILL.md`; `references/docs-structure.md`; `docs/tasks.md`.
- **Create/Change:** `docs/dev/PROGRESS.md`.
- **Depends on:** —.
- **Official docs:** not needed: internal doc template.
- **shadcn components:** none.
- **Out of scope:** application code; milestone re-planning.
- **Done when:** `PROGRESS.md` shows current phase M0, task table from this plan, `Locked design: none`, and blockers list.
- **Checks:** review against `references/docs-structure.md` template.
- **Docs to update:** dev (`PROGRESS.md`).
- **Status:** done.

### M0-P1.2 — Record toolchain versions and official docs in `docs/dev/references.md`
- **Responsibility:** Verify installed toolchain versions and record matching official documentation URLs.
- **Read:** `SKILL.md` §2; `docs/PRD.md` stack row; `PROGRESS.md`.
- **Create/Change:** `docs/dev/references.md`.
- **Depends on:** M0-P1.1.
- **Official docs:** official install/version pages for Rust, Node, Tauri, Next.js, shadcn/ui; record URL, version, date checked.
- **shadcn components:** none.
- **Out of scope:** installing or upgrading tools.
- **Done when:** every stack tool has installed version + official URL + check date in `references.md`.
- **Checks:** verify commands reported in chat with actual output.
- **Docs to update:** dev (`references.md`).
- **Status:** done.

### M0-P1.3 — Write ADR-001 for SQLite data-access/migration library
- **Responsibility:** Choose the SQLite access and migration library before any dependency is installed.
- **Read:** `references/adr.md`; `docs/PRD.md` §5.2, §6; `references.md`; `PROGRESS.md`.
- **Create/Change:** `docs/dev/decisions/ADR-001-sqlite-access.md`.
- **Depends on:** M0-P1.2.
- **Official docs:** current official docs for each compared candidate; record in ADR sources.
- **shadcn components:** none.
- **Out of scope:** installing crates; Tauri plugin selection beyond stated comparison.
- **Done when:** comparison table has real current data, decision, rejected options, exit path, sources.
- **Checks:** review ADR against `references/adr.md`; no `unverified` value without reason.
- **Docs to update:** dev (`decisions/`, `references.md`).
- **Status:** done.

### M0-P1.4 — Write ADR-002 for typed Rust-to-TypeScript bindings generator
- **Responsibility:** Choose the Rust→TS typed bindings generator before installing it.
- **Read:** `references/adr.md`; `docs/PRD.md` §5.1; `references.md`; `PROGRESS.md`.
- **Create/Change:** `docs/dev/decisions/ADR-002-typed-bindings.md`.
- **Depends on:** M0-P1.2.
- **Official docs:** current official docs for compared generators; record in ADR sources.
- **shadcn components:** none.
- **Out of scope:** installing generator; writing commands.
- **Done when:** ADR comparison, decision, rejected options, exit path, sources complete.
- **Checks:** review against `references/adr.md`.
- **Docs to update:** dev (`decisions/`, `references.md`).
- **Status:** done.

### M0-P1.5 - Scaffold Next.js App Router frontend with official scaffolder
- **Responsibility:** Generate the frontend skeleton using the official Next.js CLI.
- **Read:** `references.md`; `SKILL.md` §1–§2; `PROGRESS.md`.
- **Create/Change:** generated Next.js files (e.g. `package.json`, `src/app/layout.tsx`, `src/app/page.tsx`) and starter lockfile.
- **Depends on:** M0-P1.1, M0-P1.2.
- **Official docs:** Next.js App Router setup docs for installed version.
- **shadcn components:** none.
- **Out of scope:** Tauri shell; shadcn init; business features.
- **Done when:** generated app starts and builds with default scaffold.
- **Checks:** run generated dev server smoke and production build; log result.
- **Docs to update:** dev (`workflows.md` when created).
- **Status:** done.

### M0-P1.6 - Scaffold Tauri app with official CLI and configure `frontendDist`
- **Responsibility:** Generate the Tauri shell wired to the frontend output directory.
- **Read:** `references.md`; `SKILL.md` §1–§2; `PROGRESS.md`; ADR-002 context.
- **Create/Change:** generated `src-tauri/` files; `src-tauri/tauri.conf.json` (`frontendDist: "../out"`).
- **Depends on:** M0-P1.5.
- **Official docs:** Tauri setup docs for installed version.
- **shadcn components:** none.
- **Out of scope:** static export config; capabilities hardening beyond scaffold minimum.
- **Done when:** `tauri dev` launches the scaffold window and points at the configured frontend output.
- **Checks:** run `tauri dev` smoke; report output/errors.
- **Docs to update:** dev (`workflows.md`).
- **Status:** done.

### M0-P1.7 - Configure Next.js static export
- **Responsibility:** Enforce static export output with no server runtime features.
- **Read:** `SKILL.md` §1; `docs/PRD.md` §5.1; `references.md`; `PROGRESS.md`.
- **Create/Change:** `next.config.*` (set `output: 'export'`); remove/avoid server-only routes.
- **Depends on:** M0-P1.6.
- **Official docs:** Next.js static export docs for installed version.
- **shadcn components:** none.
- **Out of scope:** Tauri Rust commands; UI design.
- **Done when:** production build emits `out/` and app has no Server Actions, Route Handlers requiring server, or SSR dependency.
- **Checks:** production build succeeds; inspect output folder exists.
- **Docs to update:** dev (`workflows.md`).
- **Status:** done.

### M0-P1.8 - Create Rust workspace skeleton
- **Responsibility:** Establish the Rust workspace and module layout per PRD §5.1 and skill §5.
- **Read:** `docs/PRD.md` §5.1; `SKILL.md` §5; `PROGRESS.md`.
- **Create/Change:** root `Cargo.toml`; `core/` crate stub; `db/` crate stub; `src-tauri/src/{commands,services,models,errors}/` module stubs.
- **Depends on:** M0-P1.6.
- **Official docs:** Cargo workspace docs for installed Rust version.
- **shadcn components:** none.
- **Out of scope:** domain implementation; DB schema; Tauri commands.
- **Done when:** `core` has no dependency on Tauri/UI/DB; `db` depends on SQLite choice from ADR-001; workspace checks compile.
- **Checks:** `cargo check`, `cargo test` at workspace root; report result.
- **Docs to update:** dev (`architecture.md` stub).
- **Status:** done.

### M0-P1.9 — Initialize shadcn/ui via CLI and configure MCP server
- **Responsibility:** Install shadcn/ui with the official CLI and verify MCP availability.
- **Read:** `SKILL.md` §1; `references.md`; `PROGRESS.md`.
- **Create/Change:** shadcn config files, `src/components/ui/` generated files, `src/lib/utils.ts` if generated; `docs/dev/components.md`.
- **Depends on:** M0-P1.7.
- **Official docs:** shadcn/ui installation + MCP docs for installed version.
- **shadcn components:** only those emitted by CLI init; record names.
- **Out of scope:** hand-editing `components/ui/`; custom components.
- **Done when:** shadcn initialized through CLI, MCP reachable/configured, components recorded.
- **Checks:** verify MCP connection; run frontend typecheck/lint after init.
- **Docs to update:** dev (`components.md`, `workflows.md`).
- **Status:** done.

### M0-P1.10 - Configure frontend scripts for typecheck, lint, build, test
- **Responsibility:** Define working frontend verification scripts and document them.
- **Read:** `SKILL.md` §7; `references/verification.md`; `PROGRESS.md`.
- **Create/Change:** `package.json` scripts; lint/test configs; `docs/dev/workflows.md`.
- **Depends on:** M0-P1.9.
- **Official docs:** docs for installed Next.js/ESLint/test runner versions (record in `references.md`).
- **shadcn components:** none.
- **Out of scope:** CI workflow; Rust checks; feature code.
- **Done when:** typecheck, lint, test, build each run from documented commands.
- **Checks:** run all four scripts and report actual results.
- **Docs to update:** dev (`workflows.md`).
- **Status:** done.

### M0-P1.11 - Configure Rust workspace fmt, clippy, test commands
- **Responsibility:** Define lint/format/test commands for the Rust workspace and document them.
- **Read:** `references/verification.md`; `PROGRESS.md`.
- **Create/Change:** workspace config for rustfmt/clippy; `docs/dev/workflows.md`.
- **Depends on:** M0-P1.8.
- **Official docs:** Rust/Clippy docs for installed toolchain; record version.
- **shadcn components:** none.
- **Out of scope:** domain tests; frontend scripts.
- **Done when:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` pass on clean skeleton.
- **Checks:** run three commands; report output.
- **Docs to update:** dev (`workflows.md`).
- **Status:** done.

### M0-P1.12 — Add Windows CI workflow running configured checks
- **Responsibility:** Automate all verification checks on Windows CI.
- **Read:** `references/verification.md`; `docs/dev/workflows.md`; `PROGRESS.md`.
- **Create/Change:** `.github/workflows/ci.yml`.
- **Depends on:** M0-P1.10, M0-P1.11.
- **Official docs:** CI provider docs for runner/tool setup versions used.
- **shadcn components:** none.
- **Out of scope:** release signing; packaging; deploy.
- **Done when:** CI runs typecheck, lint, tests, build, Rust fmt/clippy/test on Windows and passes.
- **Checks:** workflow run result or local equivalent documented; report.
- **Docs to update:** dev (`workflows.md`).
- **Status:** done.

### M0-P1.13 — Write initial `docs/dev/architecture.md`
- **Responsibility:** Document layer boundaries, crates, and IPC/binding contracts.
- **Read:** `docs/PRD.md` §5.1; `SKILL.md` §5; `docs/tasks.md`; `PROGRESS.md`.
- **Create/Change:** `docs/dev/architecture.md`.
- **Depends on:** M0-P1.8.
- **Official docs:** not needed: project architecture.
- **shadcn components:** none.
- **Out of scope:** implementation details not yet built; user docs.
- **Done when:** doc states responsibilities of `core`, `db`, `src-tauri`, frontend layers, and how typed bindings flow.
- **Checks:** review against PRD §5.1 and skill §5; no contradictions.
- **Docs to update:** dev (`architecture.md`).
- **Status:** done.

### M0-P2.1 — Draft 10 distinct design proposals and STOP
- **Responsibility:** Produce the Phase 2 design matrix for user selection.
- **Read:** `references/design-matrix.md`; `docs/PRD.md` §10, §12; `PROGRESS.md`.
- **Create/Change:** `docs/dev/design-matrix.md`.
- **Depends on:** M0-P1.7, M0-P1.9.
- **Official docs:** not needed: design process document.
- **shadcn components:** proposals must be buildable with shadcn/ui and theme variables.
- **Out of scope:** building previews; implementing UI.
- **Done when:** 10 proposals differ on at least 3 axes each, meet contrast rules, end with "Pick a number (mixing is allowed)."; response stops there.
- **Checks:** self-check difference matrix against `references/design-matrix.md` rules.
- **Docs to update:** dev (`design-matrix.md`).
- **Status:** done.

### M0-P2.1a — Preview design proposal #1 (Atelier Clair)
- **Responsibility:** Build a static, throwaway preview of proposal #1 for the design gate (user requested previews #1, #3, #8; gate caps previews at 3, one task each).
- **Read:** `references/design-matrix.md`; `docs/dev/design-matrix.md`; `docs/PRD.md` §10, §12; `PROGRESS.md`.
- **Create/Change:** `src/app/preview/atelier-clair/page.tsx`; `src/features/design-preview/atelier-clair/{atelier-clair-preview,nav-rail,quote-editor}.tsx`; `{tokens,mock-data}.ts`; shadcn CLI components `table`, `badge`, `input`, `separator`.
- **Depends on:** M0-P2.1.
- **Official docs:** Next.js 16.5.3 Font Optimization (local `node_modules/next/dist/docs/app/getting-started/fonts.md`; URL in `references.md`); shadcn registry searched via MCP, added via CLI.
- **shadcn components:** `button` (existing) + `table`, `badge`, `input`, `separator` (installed via CLI 2026-12-21).
- **Out of scope:** real business logic/data; app shell; auth; previews #3/#8; RTL toggle; any Phase 3 work.
- **Done when:** `/preview/atelier-clair` builds as a static route and renders proposal #1's shell + quote editor with light/dark tokens and the stock-warning, "à vérifier" and `PIECE_TOO_WIDE` states; no console errors.
- **Checks:** `npm run typecheck`, `npm run lint`, `npm test`, `npm run build` (5/5 static pages incl. `/preview/atelier-clair`); dev smoke in browser at 800 px (no horizontal overflow, light + dark, 0 console errors).
- **Docs to update:** dev (`components.md`, `references.md`, `design-matrix.md`, `workflows.md`, `PROGRESS.md`).
- **Status:** done.

### M0-P2.1b — Preview design proposal #3 (Cartouche)
- **Responsibility:** Build a static, throwaway preview of proposal #3 for the design gate (second of the 3 user-requested previews).
- **Read:** `references/design-matrix.md`; `docs/dev/design-matrix.md`; `docs/PRD.md` §10, §12; `PROGRESS.md`.
- **Create/Change:** `src/app/preview/cartouche/page.tsx`; `src/features/design-preview/cartouche/{cartouche-preview,quote-list,document-pane,document-page}.tsx`; `{tokens,mock-data}.ts`; shadcn CLI component `tabs`.
- **Depends on:** M0-P2.1.
- **Official docs:** Next.js 16.5.3 Font Optimization (local `node_modules/next/dist/docs/app/getting-started/fonts.md`); shadcn registry searched via MCP, added via CLI.
- **shadcn components:** `button`, `table`, `badge`, `input`, `separator` (existing) + `tabs` (installed via CLI 2026-12-21).
- **Out of scope:** real business logic/data; app shell/auth; preview #8; RTL toggle; any Phase 3 work.
- **Done when:** `/preview/cartouche` builds as a static route rendering proposal #3: master-detail 2-pane, editorial serif + Naskh headings, registration red accent, 0 radius, light/dark tokens, margin note for the stock warning, inline dimension error, section tabs (Aperçu / Calcul / Conditions / Historique); no console errors.
- **Checks:** `npm run typecheck`, `npm run lint`, `npm test`, `npm run build` (6/6 static pages incl. `/preview/cartouche`); browser smoke at 800 px light + dark, 0 console errors, no horizontal overflow.
- **Docs to update:** dev (`components.md`, `design-matrix.md`, `workflows.md`, `PROGRESS.md`).
- **Status:** done.

### M0-P2.1c — Preview design proposal #8 (Contraste Max)
- **Responsibility:** Build a static, throwaway preview of proposal #8 (third of the user-requested previews).
- **Create/Change:** would have been `src/app/preview/contraste-max/page.tsx` + `src/features/design-preview/contraste-max/**`.
- **Depends on:** M0-P2.1.
- **Out of scope:** everything else.
- **Done when:** not applicable.
- **Checks:** not run.
- **Docs to update:** `design-matrix.md`, `PROGRESS.md`.
- **Status:** cancelled — user stopped previews after #1/#3 and picked design #1; M0-P2.2 locked.

### M0-P2.2 — Lock chosen design in `docs/dev/design.md`
- **Responsibility:** Record the user-selected design as the binding UI contract.
- **Read:** `docs/dev/design-matrix.md`; user's explicit pick; `references/design-matrix.md`.
- **Create/Change:** `docs/dev/design.md`; remove throwaway preview artifacts (`src/app/preview/**`, `src/features/design-preview/**`).
- **Depends on:** M0-P2.1 + explicit user number.
- **Official docs:** not needed: locked design record; IBM Plex OFL 1.1 license text verified at `https://raw.githubusercontent.com/IBM/plex/master/LICENSE.txt` (2026-12-21); `next/font/local` per local Next.js 16.5.3 Font Optimization guide.
- **shadcn components:** record component conventions agreed in lock (`button`, `table`, `badge`, `input`, `separator`, `tabs`; Base UI `base-nova`; theme via CSS variables; logical properties).
- **Out of scope:** any Phase 3 implementation before this card is done; applying tokens/fonts to the app (M2-P4.2).
- **Done when:** lock records chosen number/name, date, light/dark tokens, fonts, radius, spacing/density, layout shell, component conventions, RTL rules.
- **Checks:** confirm lock explicitly references user's pick number (#1); measured contrast computed (all pairs pass); update `PROGRESS.md` locked design field; typecheck/lint/test/build exit 0 (4/4 static pages after preview removal).
- **Docs to update:** dev (`design.md`, `PROGRESS.md`, `design-matrix.md`, `architecture.md`, `components.md`, `workflows.md`, `references.md`).
- **Status:** done.

### M0-P3.1 — Define core numeric newtypes
- **Responsibility:** Implement checked integer unit types for all domain quantities.
- **Read:** `docs/PRD.md` §4.1; `architecture.md`; `PROGRESS.md`.
- **Create/Change:** `core/src/num.rs`, `core/src/lib.rs`, unit tests.
- **Depends on:** M0-P2.2, M0-P1.8.
- **Official docs:** not needed: pure Rust std integer types.
- **shadcn components:** none.
- **Out of scope:** pricing logic; DB persistence.
- **Done when:** centimes, basis points, millimetres, milli-units, milli-centimes types exist with checked add/sub/mul helpers and boundary tests; no floats.
- **Checks:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test -p print-studio-core` (package name is `print-studio-core`).
- **Docs to update:** dev (`architecture.md` if module list changes).
- **Status:** done.

### M0-P3.2 — Implement integer rounding helpers in core
- **Responsibility:** Provide the normative rounding primitives.
- **Read:** `docs/PRD.md` §4.1; `core/src/num.rs`.
- **Create/Change:** `core/src/rounding.rs`, tests.
- **Depends on:** M0-P3.1.
- **Official docs:** not needed: pure integer math.
- **shadcn components:** none.
- **Out of scope:** applying rounding in pricing pipeline.
- **Done when:** half-up, negative half-away-from-zero, ceil, and integer div helpers match §4.1 with edge-case tests.
- **Checks:** `cargo test -p print-studio-core` (package name is `print-studio-core`); include tie/negative/large `i128` cases.
- **Docs to update:** dev (`architecture.md` module map; `PROGRESS.md`).
- **Status:** done.

### M0-P3.3 — Add no-float enforcement for `core`
- **Responsibility:** Fail CI when floats enter money, quantity, or percent code paths in `core`.
- **Read:** `docs/PRD.md` §4.1, AC-2; `references/verification.md`; `workflows.md`.
- **Create/Change:** check script (e.g. `scripts/check-no-floats.*`) + CI step + docs.
- **Depends on:** M0-P3.1, M0-P1.11.
- **Official docs:** not needed: project check.
- **shadcn components:** none.
- **Out of scope:** enforcement outside `core` money/qty/percent code or generated bindings.
- **Done when:** check passes on clean core and fails on a test fixture containing `f32`/`f64`.
- **Checks:** run `npm run check:no-floats` on clean `core` + synthetic violation fixture (and comments/strings fixture); report both results.
- **Docs to update:** dev (`workflows.md`, `architecture.md`, `PROGRESS.md`).
- **Status:** done.

### M0-P3.4 — Implement roll-material consumption calculation
- **Responsibility:** Implement normative roll length/orientation calculation.
- **Read:** `docs/PRD.md` §7.3; `core/src/rounding.rs`.
- **Create/Change:** `core/src/materials/roll.rs`, tests.
- **Depends on:** M0-P3.2.
- **Official docs:** not needed: PRD formula.
- **shadcn components:** none.
- **Out of scope:** pricing/markup; stock deduction.
- **Done when:** orientation with min L (tie not rotated), printable width, n_across, rows, L, waste `L_billed`, full-width/exact-area policy, and `PIECE_TOO_WIDE` behavior match §7.3; tested including invalid fit.
- **Checks:** `cargo test -p print-studio-core` (package name is `print-studio-core`); V1 inputs produce 6020 mm / 301 000 c full-width (and 3750 mm / 187 500 c exact-area).
- **Docs to update:** dev (`architecture.md` module map; `PROGRESS.md`).
- **Status:** done.

### M0-P3.5 — Implement operation cost calculation and printed-area helper
- **Responsibility:** Implement operation unit-to-cost math with minimum charge.
- **Read:** `docs/PRD.md` §7.5, §7.9 V1; `core/src/rounding.rs`.
- **Create/Change:** `core/src/operations.rs`, tests.
- **Depends on:** M0-P3.2.
- **Official docs:** not needed: PRD formula.
- **shadcn components:** none.
- **Out of scope:** operation catalog CRUD; template resolver.
- **Done when:** `units × rate` half-up then max with min charge for printed_area (x sides), per_piece, perimeter_m, length_m, hours, fixed; tested.
- **Checks:** `cargo test -p print-studio-core` (package name is `print-studio-core`); V1 values 90 000 c print + 8 000 c finish.
- **Docs to update:** dev/none.
- **Status:** done.

### M0-P3.6 — Implement pricing pipeline steps 1–7 and margin-floor calculation
- **Responsibility:** Implement deterministic pure pricing pipeline producing full breakdown.
- **Read:** `docs/PRD.md` §7.1–7.2, §7.8–7.9; `core/src/operations.rs`.
- **Create/Change:** `core/src/pricing.rs`, `core/src/breakdown.rs`, tests.
- **Depends on:** M0-P3.2, M0-P3.5.
- **Official docs:** not needed: PRD formula.
- **Shadcn components:** none.
- **Out of scope:** rule-scope selection from DB; persistence.
- **Done when:** steps 1–7 accept inputs for margin, volume tier, client adjustment, manual discount, min charge, rounding step, override; breakdown records inputs + every intermediate; effective margin bp floor formula matches §7.8.
- **Checks:** `cargo test -p print-studio-core` (package name is `print-studio-core`); V1 expectations 399000→538650→511718→510000, 2176 bp.
- **Docs to update:** dev/none.
- **Status:** done.

### M0-P3.7 — Implement sheet imposition calculation
- **Responsibility:** Implement normative digital-sheet imposition calculation.
- **Read:** `docs/PRD.md` §7.4, §7.9 V3; `core/src/rounding.rs`.
- **Create/Change:** `core/src/imposition.rs`, tests.
- **Depends on:** M0-P3.2.
- **Official docs:** not needed: PRD formula.
- **shadcn components:** none.
- **Out of scope:** sheet cost accounting; PDF layout.
- **Done when:** both orientations evaluated, max pieces/sheet wins (tie not rotated), sheets_base/waste/setup formula; tested; V3 inputs yield 24/sheet, 44 after waste, 46 total.
- **Checks:** `cargo test -p print-studio-core` (package name is `print-studio-core`).
- **Docs to update:** dev/none.
- **Status:** done.

### M0-P3.8 — Implement FIFO lot consumption function in core
- **Responsibility:** Implement pure FIFO consumption across lots.
- **Read:** `docs/PRD.md` §7.6, §7.9 V2; `core/src/num.rs`.
- **Create/Change:** `core/src/stock/fifo.rs`, tests.
- **Depends on:** M0-P3.1.
- **Official docs:** not needed: PRD algorithm.
- **shadcn components:** none.
- **Out of scope:** DB transactions; negative lot creation (M1); job lifecycle.
- **Done when:** consumes oldest `received_at` first, tie lowest lot id, splits across lots into one movement per lot, returns cost per lot; tested with V2 (10 m + 2 m, 580 000 c).
- **Checks:** `cargo test -p print-studio-core` (package name is `print-studio-core`).
- **Docs to update:** dev/none.
- **Status:** done.

### M0-P3.9 — Add V1 golden-vector regression test
- **Responsibility:** Lock the V1 bâche banner vector as a regression test.
- **Read:** `docs/PRD.md` §7.9 V1; `core/src/pricing.rs`.
- **Create/Change:** `core/tests/golden_v1.rs` (and fixtures if needed).
- **Depends on:** M0-P3.4–P3.6.
- **Official docs:** not needed: PRD vector.
- **shadcn components:** none.
- **Out of scope:** PDF rendering of the example.
- **Done when:** test asserts every intermediate/breakdown value, `P_final = 510 000 c`, effective margin 2176 bp, and 1000 repeated runs identical (AC-1).
- **Checks:** `cargo test -p print-studio-core --test golden_v1` (package name is `print-studio-core`).
- **Docs to update:** dev (`architecture.md`/tests note).
- **Status:** done.

### M0-P3.10 — Add V2 FIFO golden-vector test
- **Responsibility:** Lock the V2 FIFO vector as a regression test.
- **Read:** `docs/PRD.md` §7.9 V2; `core/src/stock/fifo.rs`.
- **Create/Change:** `core/tests/golden_v2_fifo.rs`.
- **Depends on:** M0-P3.8.
- **Official docs:** not needed: PRD vector.
- **shadcn components:** none.
- **Out of scope:** DB movements (covered M1).
- **Done when:** asserts two movements 10 000 and 2 000 milli-m, costs 480 000 c and 100 000 c, lot remainders 0 and 48 000, total 580 000 c.
- **Checks:** `cargo test -p print-studio-core --test golden_v2_fifo` (package name is `print-studio-core`).
- **Docs to update:** dev/none.
- **Status:** done.

### M0-P3.11 — Add V3 imposition golden-vector test
- **Responsibility:** Lock the V3 card imposition vector as a regression test.
- **Read:** `docs/PRD.md` §7.9 V3; `core/src/imposition.rs`.
- **Create/Change:** `core/tests/golden_v3_imposition.rs`.
- **Depends on:** M0-P3.7.
- **Official docs:** not needed: PRD vector.
- **shadcn components:** none.
- **Out of scope:** PDF flyer layout.
- **Done when:** asserts 24 sheets/sheet both orientations tie → not rotated, 42 base, 44 after 3% waste, 46 total with setup 2.
- **Checks:** `cargo test -p print-studio-core --test golden_v3_imposition` (package name is `print-studio-core`).
- **Docs to update:** dev/none.
- **Status:** done.

### M0-P3.12 — Implement SQLite connection factory with required PRAGMAs
- **Responsibility:** Open SQLite connections configured per PRD.
- **Read:** `docs/PRD.md` §5.2; ADR-001; `PROGRESS.md`.
- **Create/Change:** `db/src/connection.rs`, tests.
- **Depends on:** M0-P1.3, M0-P2.2.
- **Official docs:** chosen SQLite library + SQLite PRAGMA docs for installed version.
- **shadcn components:** none.
- **Out of scope:** migrations; repositories.
- **Done when:** every connection sets WAL, `foreign_keys=ON`, `synchronous=FULL`; test asserts PRAGMA values.
- **Checks:** `cargo test -p print-studio-db` (package name is `print-studio-db`).
- **Docs to update:** dev (`architecture.md`).
- **Status:** done.

### M0-P3.13 — Implement forward-only migration runner
- **Responsibility:** Apply versioned migrations at startup and track checksums.
- **Read:** `docs/PRD.md` §5.2; ADR-001; `db/src/connection.rs`.
- **Create/Change:** `db/src/migrations.rs`, `db/migrations/`, tests.
- **Depends on:** M0-P3.12.
- **Official docs:** chosen SQLite library migration guidance if any.
- **shadcn components:** none.
- **Out of scope:** domain schema; backup archive `.pdbak`.
- **Done when:** migrations apply in order, record `schema_migrations(version, applied_at, checksum)`, reject changed applied migration, and expose startup hook.
- **Checks:** `cargo test -p print-studio-db` (package name is `print-studio-db`); include idempotent re-run and checksum mismatch tests.
- **Docs to update:** dev (`architecture.md`).
- **Status:** done.

### M0-P3.14 — Implement pre-migration DB snapshot/restore helper
- **Responsibility:** Provide local DB snapshot backup and restore for migration safety.
- **Read:** `docs/PRD.md` §5.2; `db/src/migrations.rs`.
- **Create/Change:** `db/src/backup.rs`, tests.
- **Depends on:** M0-P3.13.
- **Official docs:** SQLite backup/restore API docs for chosen library.
- **shadcn components:** none.
- **Out of scope:** `.pdbak` archive, PDFs, encryption (M4); scheduling.
- **Done when:** consistent snapshot file created before migration and restore replaces DB atomically with error handling.
- **Checks:** `cargo test -p print-studio-db` (package name is `print-studio-db`); snapshot integrity test.
- **Docs to update:** dev (`architecture.md`).
- **Status:** done.

### M0-P3.15 — Add migration-failure restore test
- **Responsibility:** Prove a failed migration restores the snapshot and previous schema.
- **Read:** `docs/PRD.md` AC-13, §5.2; `db/src/backup.rs`; `db/src/migrations.rs`.
- **Create/Change:** `db/tests/migration_failure.rs`.
- **Depends on:** M0-P3.14.
- **Official docs:** not needed: project test.
- **shadcn components:** none.
- **Out of scope:** UI error presentation (M4).
- **Done when:** synthetic failing migration restores backup, app opens previous schema version, returns actionable error data.
- **Checks:** `cargo test -p print-studio-db --test migration_failure` (package name is `print-studio-db`).
- **Docs to update:** dev/none.
- **Status:** done.

### M0-P3.16 — Create fixed Arabic/FR/bilingual PDF test corpus fixtures
- **Responsibility:** Define deterministic sample content for Arabic PDF correctness evaluation.
- **Read:** `docs/PRD.md` §9.4, §15, AC-14; `PROGRESS.md`.
- **Create/Change:** `tests/fixtures/pdf/` corpus definitions (FR, AR, bilingual with Arabic client name + Latin product code, RTL tables, amounts).
- **Depends on:** M0-P2.2.
- **Official docs:** not needed: project fixtures.
- **shadcn components:** none.
- **Out of scope:** selecting PDF engine; production PDF templates.
- **Done when:** fixed corpus covers shaping, bidi, RTL tables, mixed-direction runs, and numeric formats.
- **Checks:** review fixtures against AC-14 requirements.
- **Docs to update:** dev (`architecture.md`/test strategy).
- **Status:** done.

### M0-P3.17 — Run PDF engine candidate spike against corpus
- **Responsibility:** Evaluate candidate Rust PDF libraries for Arabic/bilingual rendering.
- **Read:** `tests/fixtures/pdf/`; `docs/PRD.md` §9.1, AC-14; `references.md`.
- **Create/Change:** throwaway harness under `spikes/pdf/`; results `docs/dev/spikes/pdf-arabic.md`.
- **Depends on:** M0-P3.16.
- **Official docs:** current official docs for each candidate version tested.
- **shadcn components:** none.
- **Out of scope:** production PDF integration; bundling into app.
- **Done when:** candidate outputs evaluated for shaping, bidi, RTL tables, bundled fonts (no system Arabic fonts needed); evidence recorded with pass/fail.
- **Checks:** render corpus outputs; inspect generated images/PDFs; record observations.
- **Docs to update:** dev (`spikes/pdf-arabic.md`, `references.md`).
- **Status:** done.
- **Outcome (2026-12-23):** harness `spikes/pdf/` (4 standalone candidate crates + shared corpus crate) generated 24 PDFs; evidence in `docs/dev/spikes/pdf-arabic.md`. AC-14: Typst 0.15.1 PASS, laminapdf 0.9.0 PASS, printpdf 0.14.0 PASS; krilla 0.8.2 FAIL (no bidi resolution/mixed-script support). All PDFs embed bundled IBM Plex fonts as subset `/Type0` with `/ToUnicode`; 0 Arabic-Indic digits. Engine choice deferred to M0-P3.18/ADR-003.

### M0-P3.18 — Write ADR-003 selecting the PDF engine
- **Responsibility:** Record PDF engine choice based on spike evidence.
- **Read:** `references/adr.md`; `docs/dev/spikes/pdf-arabic.md`; `PROGRESS.md`.
- **Create/Change:** `docs/dev/decisions/ADR-003-pdf-engine.md`.
- **Depends on:** M0-P3.17.
- **Official docs:** candidate official docs/licenses for chosen version.
- **shadcn components:** none.
- **Out of scope:** committing to a library if AC-14 did not pass.
- **Done when:** ADR has comparison table, decision (or blocked decision), rejected options, exit path, sources; only accepted if corpus passes.
- **Checks:** review against `references/adr.md`; confirm AC-14 evidence attached.
- **Docs to update:** dev (`decisions/`, `PROGRESS.md`).
- **Status:** done.
- **Outcome (2026-12-23):** `docs/dev/decisions/ADR-003-pdf-engine.md` accepted — **Typst 0.15.1** (`typst`/`typst-layout`/`typst-pdf`, exact pins) selected behind a thin adapter in `src-tauri/src/services/pdf/`; comparison table covers Typst, laminapdf 0.9.0, printpdf 0.14.0 with attached AC-14 evidence (`docs/dev/spikes/pdf-arabic.md`, corpus v1); krilla 0.8.2 rejected (AC-14 fail); exit path printpdf 0.14.0 / laminapdf 0.9.0. No PDF dependency added to the app yet (first added at M2-P3.10).

### M0-P3.19 — Build client-side i18n proof (FR/AR RTL)
- **Responsibility:** Prove per-user FR/AR i18n with RTL and static export compatibility.
- **Read:** `docs/PRD.md` §5.1, §10; `design.md`; `PROGRESS.md`.
- **Create/Change:** `src/lib/i18n/` provider + FR/AR bundled catalogs; minimal page toggle for proof.
- **Depends on:** M0-P2.2.
- **Official docs:** i18n approach docs if library used; otherwise not needed.
- **shadcn components:** none (proof only).
- **Out of scope:** full translation catalog; locale route prefixes (forbidden).
- **Done when:** static export builds; toggle switches language and RTL direction per user without route prefixes; Western digits displayed.
- **Checks:** frontend typecheck/lint/build; runtime smoke toggle.
- **Docs to update:** dev (`architecture.md`).
- **Status:** done.
- **Outcome (2026-12-23):** client-side i18n proof at `src/lib/i18n/` — `I18nProvider`/`useI18n` with `useSyncExternalStore` over a `localStorage` preference (`print-studio.locale`), bundled FR/AR proof catalogs (no i18n library), `<html lang dir>` sync and Base UI `DirectionProvider` (shadcn `direction` added via CLI, per `design.md`); root layout wrapped; `/` minimal toggle page with logical properties and `<bdi dir="ltr">` Western-digit samples (`12 500 DA`, `23/12/2026`, `1 250 m²`). Tests (`src/lib/i18n/i18n.test.tsx`, 3 tests; 5 total) pass; `npm run typecheck`, `npm run lint`, `npm run build` exit 0 (4/4 static pages, no locale route prefixes); static `out/` browser smoke: FR→AR toggles language + RTL, `localStorage` persists across reload, path stays `/`, 0 console errors. Full catalog/per-user account wiring deferred to M2-P3.15.

### M0-P3.20 — Configure typed bindings generator and sample command types
- **Responsibility:** Prove Rust→TS generated types from a sample Tauri command.
- **Read:** ADR-002; `references.md`; `src-tauri/src/commands/`.
- **Create/Change:** generator config; one sample command in `src-tauri/src/commands/`; generated TS bindings; small adapter consumer in `src/lib/`.
- **Depends on:** M0-P1.4, M0-P1.8.
- **Official docs:** chosen generator docs for installed version.
- **shadcn components:** none.
- **Out of scope:** real business commands; full adapter layer.
- **Done when:** generated TS types compile against frontend and sample command returns a typed response through a service adapter (no direct `invoke` in UI).
- **Checks:** binding generation command, frontend typecheck, dev smoke.
- **Docs to update:** dev (`workflows.md`, `architecture.md`).
- **Status:** done.
- **Outcome (2026-12-23):** tauri-specta 2.0.0-rc.30 + specta 2.0.0-rc.29 + specta-typescript 0.0.16 exact-pinned (ADR-002) with `@tauri-apps/api` 2.13.0 (generated bindings runtime; no third-party dependency); workspace `rust-version`/`clippy.toml msrv` bumped to 1.95 (specta rc.29 requirement; CI 1.100.1). `src-tauri/src/bindings.rs` builds `ErrorHandlingMode::Result` + `collect_commands![probe_message]`; `src-tauri/examples/export_bindings.rs` emits committed `src/lib/bindings.ts` (`npm run bindings:generate`, deterministic SHA-256; `npm run bindings:check` + CI `rust` job diff step). Wire contract fixed: camelCase DTO fields, `CommandError { code: ErrorCode (SCREAMING_SNAKE_CASE), message }` in `{ status: "ok", data } | { status: "error", error }`. Sample command `probe_message` (`commands/probe.rs` → `services/probe.rs`, 3 Rust tests) + DTOs `models/probe.rs`; frontend contract `src/lib/services/probe.ts`, Tauri adapter `src/lib/adapters/probe.ts` (only importer of `@/lib/bindings`; 3 Vitest tests), hook/card `src/features/bindings-proof/` on the `/` proof page. Verified: binding generation, `npm run typecheck`, `npm run lint`, `npm test` (3 files/8 tests), `npm run build` (4/4 static pages), `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` exit 0; `npm run tauri dev` smoke through adapter: typed success `{ message: "Dibond 3mm", charCount: 10 }` (FR) and `PROBE_EMPTY_MESSAGE` error (AR/RTL), URL `/`, processes stopped/ports free.

### M0-P3.21 — Add minimal Tauri capability allowlist and strict CSP proof
- **Responsibility:** Establish least-privilege Tauri capabilities and strict CSP baseline.
- **Read:** `docs/PRD.md` §5.4; `references.md`; `src-tauri/tauri.conf.json`.
- **Create/Change:** `src-tauri/capabilities/` and CSP config.
- **Depends on:** M0-P1.6.
- **Official docs:** Tauri security/capabilities/CSP docs for installed version.
- **shadcn components:** none.
- **Out of scope:** per-command business authorization (M4 hardening).
- **Done when:** no shell, no arbitrary FS, no network capability granted; strict CSP set; app loads bundled assets and sample command still works.
- **Checks:** `tauri dev` smoke; inspect capability files for forbidden permissions.
- **Docs to update:** dev (`architecture.md`).
- **Status:** done.
- **Outcome (2026-12-24):** `src-tauri/capabilities/default.json` reduced to the `"main"` window with `"permissions": []` (`core:default` removed; only `tauri-plugin-log` declared, Rust debug only, no frontend permission; no shell/fs/http/network plugins). `src-tauri/tauri.conf.json` `app.security.csp` set to strict policy: `default-src 'self'`, `script-src 'self'`, `style-src 'self'`, `img-src 'self' data:`, `font-src 'self'`, `connect-src 'self' ipc: http://ipc.localhost`, `object-src 'none'`, `base-uri 'self'`, `form-action 'none'`, `frame-ancestors 'none'`; no `'unsafe-inline'`/`'unsafe-eval'`, no remote origins, no `devCsp`. `tauri dev` CDP smoke (capability check + probe success/AR RTL error path): `probe_message` returned `{ message: "Dibond 3mm", charCount: 10 }` and `PROBE_EMPTY_MESSAGE`, while `plugin:window|get_all_windows` was denied ("not allowed"); desktop devUrl receives no CSP header from Tauri, so CSP proof ran against bundled assets: `npx tauri build --debug --no-bundle --config <temp unique identifier>` (committed identifier still default `com.tauri.dev`, which unmodified `tauri build` rejects; open issue recorded) then `target/debug/app.exe` at `http://tauri.localhost/` — CSP response header included Tauri-injected `sha256-...` script hashes, bundled `_next/static` assets loaded, injected inline `<script>` blocked (`script-src-elem`), remote `fetch` blocked (`connect-src`), probe success and typed error worked through the adapter, 0 console errors/uncaught exceptions. Full checks: typecheck/lint/test (3 files/8 tests)/build (4/4 static pages), `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace` exit 0; capability inspection: `permissions: []`, only `main`, no forbidden plugin. Docs: `architecture.md` §3.1/module map/§8, `references.md`, `PROGRESS.md`, this card. Processes stopped and ports freed.

### M0-P3.22 — Update `docs/dev/workflows.md` with verified M0 commands
- **Responsibility:** Record all verified setup/dev/build/test commands from M0.
- **Read:** `docs/dev/workflows.md`; shell history/commands from P1.5–P3.21.
- **Create/Change:** `docs/dev/workflows.md`.
- **Depends on:** M0-P3.20.
- **Official docs:** not needed: internal records.
- **shadcn components:** none.
- **Out of scope:** M1+ commands not yet verified.
- **Done when:** each documented command was run with result/date recorded.
- **Checks:** re-run key scripts; confirm none missing.
- **Docs to update:** dev (`workflows.md`).
- **Status:** done.
- **Outcome (2026-12-24):** `docs/dev/workflows.md` audited against `package.json`, `.github/workflows/ci.yml`, M0 task outcomes, and shell results, then updated with every verified M0 setup/dev/build/test command, result, and date. Added: 2026-12-24 environment/npm ci result (602 packages, 603 audited, 0 vulnerabilities); `npm run dev` smoke (HTTP 200, title `Print Studio`); `tauri dev` P3.21 capability/CSP note; bundled debug build command (`npx tauri build --debug --no-bundle --config <temp unique identifier>`) and plain-build identifier failure; Rust workspace/clippy forms; no-float fixture commands; typed bindings check now tracked (`bindings:check` clean exit 0) plus direct example/diff commands; PDF spike crate `cargo run --offline` commands (re-ran typst-spike, 6 PDFs); expanded Tests and Lint table (core 73+7, golden v1/v2/v3, db 19+1, migration_failure, app 3, bindings rows); CI local-equivalent update and remote-run status; scaffold identifier caveat. Re-run key scripts 2026-12-24: `npm ci`, `npm run bindings:check`, `npm run typecheck`, `npm run lint`, `npm run check:no-floats`, `npm test` (3 files/8 tests), `npm run build` (4/4 static pages), `npm run dev` smoke, `cargo check --workspace --all-targets`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo test -p print-studio-core`, golden tests (2+3+2), `cargo test -p print-studio-db` (19+1), `cargo test -p print-studio-db --test migration_failure` (1), `cargo test -p app` (3), fixture no-float checks (exit 0/exit 1/exit 0) — all as documented; `git diff --check` exit 0. Docs-only task: no code/dependency changes; user docs: no change.

### M0-P5.1 — Run M0 verification gate
- **Responsibility:** Confirm all M0 exit criteria with evidence.
- **Read:** `references/verification.md`; `PROGRESS.md`; `docs/tasks.md`.
- **Create/Change:** `docs/dev/PROGRESS.md` (status + verification evidence), `docs/dev/verification-m0.md` if needed.
- **Depends on:** all M0 tasks.
- **Official docs:** not needed: project verification.
- **shadcn components:** none.
- **Out of scope:** starting M1 tasks before gate results are reviewed.
- **Done when:** clean checks pass; static export builds; Tauri smoke runs; V1–V3 pass; migration restore test passes; PDF Arabic result recorded; design locked.
- **Checks:** run every command from `references/verification.md`; paste command/result table.
- **Docs to update:** dev (`PROGRESS.md`).
- **Status:** done.
- **Outcome (2026-12-24):** **PASS** — full checklist, command/result table, exit-criteria mapping, and caveats recorded in `docs/dev/verification-m0.md`. Fresh clean checks after removing `.next/`/`out/` and running `npm ci`: `npm run typecheck`, `npm run lint`, `npm run check:no-floats` (14 Rust files, 0 float tokens), `npm test` (3 files/8 tests), `npm run build` (4/4 static pages; `out/` no `/fr`/`/ar`), `npm run bindings:check`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` (cold build in fresh temporary `CARGO_TARGET_DIR`; repo git-ignored `target/` had a locked stale artifact), `cargo clippy -- -D warnings`, `cargo test --workspace` (103 tests: app 3, core 80, db 20; 0 failed) all exit 0. Targeted golden V1 (2), V2 (3), V3 (2) and `migration_failure` (1, `failed_migration_restores_snapshot_and_previous_schema`) pass. Runtime: `npm run tauri dev` CDP smoke (probe success `Dibond 3mm`/10 and `PROBE_EMPTY_MESSAGE`, AR/RTL, `plugin:window|get_all_windows` denied, 0 console errors/exceptions; desktop dev has no CSP header on external devUrl) and bundled proof build `npx tauri build --debug --no-bundle --config <temp unique identifier>` + bundled `app.exe` CDP smoke at `http://tauri.localhost/` (strict CSP header with 18 Tauri-injected `sha256-...` hashes, bundled `_next/static` assets, injected inline script blocked `script-src-elem`, remote fetch blocked `connect-src`, probe success/error, core window command denied, 0 errors). PDF Arabic result recorded (`docs/dev/spikes/pdf-arabic.md`: Typst 0.15.1/laminapdf 0.9.0/printpdf 0.14.0 PASS AC-14, krilla 0.8.2 FAIL; ADR-003 selects Typst; `typst-spike` re-run exit 0 wrote 6 PDFs; corpus 6 JSON files parse). Design lock verified (`docs/dev/design.md`: #1 Atelier Clair locked 2026-12-21; preview dirs absent). SOLID/architecture checklist checked; no direct `invoke`/`fetch`/`@tauri-apps/api` outside generated bindings and no `any`/`@ts-ignore` outside generated bindings; existing Tauri bootstrap `expect` in `src-tauri/src/lib.rs:30` noted. Processes stopped and ports 3000/9222 freed. Caveats: plain `npm run tauri build` exits 1 on scaffold identifier `com.tauri.dev` (Q2/M5-P1.1); release installers/signing not in M0; CI remote run still pending (unpushed). `docs/user/`: no change. M1 not started — gate results await review.
