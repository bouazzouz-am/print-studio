# Workflows — Setup, Run, Test, Build

Only commands actually verified on this machine are listed as verified. Add commands here as their tasks complete; do not invent script names.

Environment at latest verification (2026-12-24): Windows 11 Home 10.0.26300 x64, Node v26.13.1, npm 11.20.0, Rust 1.100.1 `stable-x86_64-pc-windows-msvc` (rustfmt 1.11.0, clippy 0.1.100), WebView2 Runtime 159.0.4402.72, Visual Studio 18 Community (MSVC linker), package manager npm (ADR-004).

## Setup

```powershell
npm ci
```

Installs frontend and Tauri CLI dependencies from `package-lock.json` (ADR-004: npm is the sole package manager). Verified 2026-12-24: `added 602 packages, and audited 603 packages`, `found 0 vulnerabilities`, exit 0.

## Development

### Web frontend only

```powershell
npm run dev
```

Next.js 16.5.3 dev server (Turbopack) at `http://localhost:3000` (verified on `127.0.0.1:3000`). Verified 2026-12-24: HTTP 200, page title **Print Studio**, `/` serves the FR/AR proof page with the bindings probe card. Stop with `Ctrl+C`; if needed terminate the process tree and free port 3000. `npm run tauri dev` also invokes this through `beforeDevCommand`.

### Design previews (temporary, removed at M0-P2.2)

Previews #1 and #3 were served at `/preview/atelier-clair` and `/preview/cartouche` during the design gate (M0-P2.1a/b) and removed when the design was locked (M0-P2.2; `src/app/preview/**` and `src/features/design-preview/**` deleted). No preview routes remain.

### Desktop app (Tauri dev)

```powershell
npm run tauri dev
```

- Tauri CLI 2.13.1 runs `beforeDevCommand` (`npm run dev`) and loads `devUrl` `http://localhost:3000`.
- Rust scaffold (`src-tauri/`) builds into the workspace `target/` directory (`target/debug/app.exe` after the root workspace was created at M0-P1.8) and opens the window titled **Print Studio**.
- First cold compile verified 2026-12-21: 345 crates, `Finished dev profile ... in 3m 24s`; window opened and Next served `GET / 200`.
- In `src-tauri/tauri.conf.json`: `build.frontendDist = "../out"`, `devUrl = "http://localhost:3000"`, `beforeDevCommand = "npm run dev"`, `beforeBuildCommand = "npm run build"`.
- To stop, close the window and press `Ctrl+C` in the terminal; if needed terminate the `cmd`/`cargo`/`app`/`node` process tree and free ports 3000/9222.
- WebView2 smoke diagnostics use remote debugging (environment variable set before launching, e.g. `$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9222"`; the CDP endpoint is `http://127.0.0.1:9222/json/list`). Verified 2026-12-23 (M0-P3.20): `/` probe card invoked `probe_message` through the service adapter → `{ message: "Dibond 3mm", charCount: 10 }`, switched to AR/RTL, and surfaced `PROBE_EMPTY_MESSAGE` for a blank message; URL stayed `/`; process tree killed and ports 3000/9222 freed.
- Verified 2026-12-24 (M0-P3.21): same smoke with the hardened capability (`src-tauri/capabilities/default.json`, `"permissions": []`) — `probe_message` success/error paths and AR/RTL still worked, while `window.__TAURI_INTERNALS__.invoke('plugin:window|get_all_windows')` was rejected with `window.get_all_windows not allowed` (capability allowlist enforced). Desktop `tauri dev` loads the external devUrl directly; Tauri does not attach a CSP header to that dev response, so the strict CSP is proven against bundled assets in the build section below. Ports 3000/9222 freed after the smoke.

## Build

```powershell
npm run build
```

Next.js production build with static export. Verified 2026-12-24: exit 0 — compiled with Turbopack, TypeScript checked, 4/4 static pages generated (`/`, `/_not-found` plus internal pages), and `out/` written with `index.html`, `404.html`, `_next/`, and public assets. `next.config.ts` sets `output: "export"` and `images.unoptimized: true` (default image loader needs a server); Tauri `build.frontendDist` is `../out`.

Static-export constraints (enforced by Next.js; do not add): Server Actions, server-dependent Route Handlers, `cookies`/`headers`, rewrites/redirects/headers config, ISR, dynamic routes without `generateStaticParams`, or the default image optimizer.

### Bundled Tauri build (debug, no installer) — M0-P3.21 proof

```powershell
npx tauri build --debug --no-bundle --config <temp-unique-identifier.json>
```

`<temp-unique-identifier.json>` is a local, uncommitted JSON override such as `{"identifier": "com.printstudio.m0proof"}`. Verified 2026-12-24:

- Plain `npm run tauri build -- --debug --no-bundle` (with the committed scaffold identifier `com.tauri.dev`) exits 1: `You must change the bundle identifier in tauri.conf.json identifier. The default value com.tauri.dev is not allowed...`.
- With the temporary identifier override: exit 0 — ran `npm run build` (4/4 static pages) and built `target/debug/app.exe` with the `out/` assets embedded and the production CSP applied.
- Launching `target/debug/app.exe` (with `$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9222"` for CDP) loaded `http://tauri.localhost/`; the CSP response header contained the configured strict directives plus Tauri-injected `sha256-...` hashes for inline scripts; bundled `/_next/static/*` assets loaded; an injected inline `<script>` was blocked (`script-src-elem` violation); `fetch('https://example.com/')` was blocked (`connect-src` violation); `probe_message` typed success and `PROBE_EMPTY_MESSAGE` error worked through the adapter; 0 console errors/uncaught exceptions. Process tree killed and port 9222 freed.
- Release `tauri build` with Windows installers (msi/nsis) has not been run yet; the unique product identifier is still open (Q2/M5) and unmodified `tauri build` remains blocked by `com.tauri.dev`.

## Rust Workspace

```powershell
cargo check --workspace --all-targets
cargo fmt --check
cargo clippy -- -D warnings
cargo clippy --workspace --all-targets -- -D warnings
cargo test
cargo test --workspace
```

Verified 2026-12-24 (rechecked at M1-P3.3): `cargo check --workspace --all-targets`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` exit 0; `cargo test --workspace` passed app 3 unit tests, core 80 (73 unit + 2 `golden_v1` + 3 `golden_v2_fifo` + 2 `golden_v3_imposition`), db 28 (25 unit + 2 `initial_schema` + 1 `migration_failure`), 0 doc-tests. `cargo clippy -- -D warnings` (the CI step form) and `cargo test` were verified earlier on 2026-12-21/2026-12-23 with the same result; `--workspace --all-targets` is the stricter local form. `cargo test` runs every workspace member and doc-tests; the core package is `print-studio-core` (not `core`), the DB package is `print-studio-db` (not `db`), and the Tauri package is `app` (lib `app_lib`). Cargo's `Compiling`/`Finished` status goes to stderr (PowerShell may render redirected native stderr as `NativeCommandError`, but exit codes are 0); Clippy emits no warnings. Workspace `rust-version` and `clippy.toml` `msrv` were raised from 1.92 to 1.95 at M0-P3.20 (specta 2.0.0-rc.29 requires Rust 1.95; CI and local toolchain are 1.100.1).

### No-float check for `core` (M0-P3.3)

```powershell
npm run check:no-floats
node scripts/check-no-floats.mjs scripts/fixtures/no-floats-clean.rs
node scripts/check-no-floats.mjs scripts/fixtures/no-floats-violation.rs
```

Runs `scripts/check-no-floats.mjs` (Node): scans all `.rs` files under `core/` (default target; pass file/directory paths to scan fixtures instead), strips comments and string/char literals, and fails (exit 1) on `f32`/`f64` tokens or float literals (`1.5`, `1e5`, `1.0f64`, `1f32`, `1.`), reporting `file:line:column`. Verified 2026-12-24: `npm run check:no-floats` exit 0 (`14 Rust file(s) scanned, 0 float tokens`); clean fixture (`floats` only in comments/strings/raw strings/char literals) exit 0 (`1 Rust file(s) scanned, 0 float tokens`); violation fixture exit 1 (`6 violation(s) in 1 Rust file(s) scanned`). Also runs in CI `frontend` job (Node pinned there).

Workspace members are `core` (`print-studio-core`, pure domain logic, no dependencies), `db` (`print-studio-db`, rusqlite 0.44.0 with `bundled` + `backup`, plus sha2 0.11.3 for migration checksums per ADR-008), and `src-tauri` (`app`, Tauri shell with `commands`/`services`/`models`/`errors` modules). Single lockfile at root `Cargo.lock`; artifacts in root `target/` (git-ignored).

### Migrations and snapshots (M0-P3.13–P3.14)

- SQL files live in `db/migrations/` as `NNNN_snake_case.sql`; conventions and the never-edit-applied rule are in `db/migrations/README.md`.
- Embed each file in `MIGRATIONS` (`db/src/migrations.rs`) with `include_str!("../migrations/NNNN_....sql")`, in strictly ascending version order. Migration 1 is `0001_initial_schema.sql` (`initial_schema`, M1-P3.1); `.gitattributes` forces LF for `*.sql` so checksums stay stable across platforms.
- Startup sequence: `open_connection(path)` → `backup::create_snapshot(&conn, snapshot_path)` (M0-P3.14) → `migrations::migrate(&mut conn)`; if migration fails, `backup::restore_snapshot(&mut conn, snapshot_path)`. The runner creates `schema_migrations`, verifies applied versions and SHA-256 checksums, and applies pending files plus their bookkeeping rows in one transaction.
- Snapshots (`db/src/backup.rs`) are plain SQLite files written with the online backup API: copy to a `<name>.tmp` sibling, verify with `PRAGMA integrity_check`, rename atomically over the target, remove stale sidecars. `restore_snapshot` verifies the snapshot before touching the live database, restores, re-applies `WAL`/`foreign_keys`/`synchronous`, and re-checks integrity; a missing or corrupt snapshot leaves the live data unchanged (`BackupError::code()` → `SNAPSHOT_MISSING` / `SNAPSHOT_INVALID`).
- `db/tests/migration_failure.rs` (M0-P3.15) proves the full failure path against a synthetic schema: snapshot, failing migration set, actionable `MigrationFailed` error (version/name/source), snapshot restore, reopen on the previous schema version with data intact and mandatory PRAGMAs re-applied, then forward migration with a fixed set.
- `cargo test -p print-studio-db` (verified 2026-12-24: 25 unit + 2 `initial_schema` + 1 `migration_failure` passed) covers the agency settings repository (PRD defaults, singleton rejection, full §6.1 field round-trip, missing row, constraint failures), the users repository (CRUD, lookups/list, disable, last login, soft delete preserving history, unique/constraint errors), the 30-table v1 schema (structure, checksum, constraints, defaults, optimistic lock, write-once documents), order/checksum recording, idempotent re-run, checksum mismatch, unknown/out-of-order applied versions, invalid sets, full rollback when a migration fails, standalone snapshot consistency, restore + PRAGMA re-application, snapshot refresh, missing/corrupt snapshot rejection, and live-DB path rejection.

Workspace lint/format config at root (M0-P1.11):
- `rustfmt.toml`: `edition = "2024"` (stable rustfmt option); everything else is rustfmt default (e.g. `max_width = 100`). `rustfmt --print-config current` confirms `edition = "2024"`.
- `clippy.toml`: `msrv = "1.95"` matching `workspace.package.rust-version` in root `Cargo.toml` (raised from 1.92 at M0-P3.20 for specta 2.0.0-rc.29), so lint suggestions stay MSRV-compatible.
- `cargo fmt --all` was run once to format the Tauri scaffold files (`src-tauri/build.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`) from 2-space to rustfmt's 4-space indentation; no logic changed.

### Typed bindings (M0-P3.20)

```powershell
npm run bindings:generate
npm run bindings:check
cargo run -p app --example export_bindings
git diff --exit-code -- src/lib/bindings.ts
```

- `npm run bindings:generate` runs `cargo run -p app --example export_bindings`, which builds the tauri-specta builder in `src-tauri/src/bindings.rs` (`ErrorHandlingMode::Result`, `collect_commands![commands::probe::probe_message]`) and writes the committed `src/lib/bindings.ts` (never hand-edit; excluded from ESLint because the generated runtime contains `any`). Verified 2026-12-23: exit 0, output path reported, deterministic SHA-256 identical across two consecutive runs (`B5C3F77F…B0F389F8`).
- `npm run bindings:check` regenerates then runs `git diff --exit-code -- src/lib/bindings.ts`. Verified 2026-12-24 (with `src/lib/bindings.ts` tracked): exit 0, clean diff. The same two commands form the CI `rust` job's drift check after checkout.
- `tauri-specta` 2.0.0-rc.30, `specta` 2.0.0-rc.29 and `specta-typescript` 0.0.16 are exact-pinned in `src-tauri/Cargo.toml` (ADR-002); `@tauri-apps/api` 2.13.0 was added to `package.json`/`package-lock.json` because the generated bindings import `invoke` from `@tauri-apps/api/core`.
- Wire contract proven by the sample `probe_message` command (`src-tauri/src/commands/probe.rs` → `src-tauri/src/services/probe.rs`): camelCase DTO fields (`models/probe.rs`), generated result union `{ status: "ok", data } | { status: "error", error: CommandError }`, `ErrorCode` as `SCREAMING_SNAKE_CASE`, safe error message. Frontend: `src/lib/services/probe.ts` (contract + `ProbeError`), `src/lib/adapters/probe.ts` (only importer of `@/lib/bindings`), `src/features/bindings-proof/` (hook + card on `/`).
- Adding a real command: define DTOs in `models/` deriving `specta::Type` (`camelCase`), add the `#[tauri::command]` in `commands/` (thin over `services/`), register it in `collect_commands![…]` in `src-tauri/src/bindings.rs`, run `npm run bindings:generate`, then expose it through a `src/lib/` service adapter. specta-typescript refuses `i64`/`u64` DTO fields by default (JS safe-integer limit); map them explicitly when money DTOs land.

### PDF engine spike (throwaway, M0-P3.17)

Run from each isolated spike crate directory under `spikes/pdf/` (not part of the root workspace or CI; `target/` and `out/` are git-ignored):

```powershell
Set-Location spikes/pdf/typst-spike; cargo run --offline
Set-Location ../laminapdf-spike; cargo run --offline
Set-Location ../printpdf-spike; cargo run --offline
Set-Location ../krilla-spike; cargo run --offline
```

Verified 2026-12-23 (M0-P3.17): all four binaries rendered all 6 corpus cases into `spikes/pdf/out/<candidate>/<case>.pdf` (24 PDFs total). Re-verified 2026-12-24: `typst-spike` `cargo run --offline` exit 0, 6 PDFs written to `spikes/pdf/out/typst/` (e.g. `ar_devis.pdf` 40 804 bytes). Results and AC-14 analysis: `docs/dev/spikes/pdf-arabic.md`; harness notes: `spikes/pdf/README.md`. PNG/text inspection artifacts from `pypdfium2`/`pypdf`/Pillow were local evidence only and are not committed.

## shadcn/ui and MCP

- Initialized 2026-12-21 with the official CLI: `npx shadcn@4.24.1 init -d --rtl --pointer --no-monorepo --yes` (Base UI per ADR-005, preset `nova`, CSS variables, neutral base, RTL, pointer cursor). It wrote `components.json`, `src/components/ui/button.tsx`, `src/lib/utils.ts`, updated `src/app/globals.css`, and added dependencies; full details in `docs/dev/components.md`.
- Add/update components only through the CLI (after searching/inspecting with the shadcn MCP tools): `npx shadcn@latest add <component>`. Verified on 2026-12-21–2026-12-23: `button` (init), `table`, `badge`, `input`, `separator`, `tabs`, and `@shadcn/direction` (`npx shadcn@latest add @shadcn/direction`, M0-P3.19). Never hand-edit `src/components/ui/`.
- MCP server is configured in `opencode.json` (`mcp.servers.shadcn`: local `npx shadcn mcp`). Verified 2026-12-21: `opencode mcp list` shows `shadcn connected`; 7 shadcn tools are loaded in the agent session; `search_items_in_registries` returned registry results.

## Tests and Lint

| Command | Verified result |
| --- | --- |
| `npm run typecheck` | Verified 2026-12-24 (M0-P3.22): exit 0 — `next typegen && tsc --noEmit` (route types generated first; tests and `vitest.config.mts` are included). |
| `npm run lint` | Verified 2026-12-24 (M0-P3.22): exit 0, clean — `eslint .`; ignores in `eslint.config.mjs` cover `.next/**`, `out/**`, `build/**`, `next-env.d.ts`, `target/**`, `src-tauri/target/**`, `coverage/**`, and generated `src/lib/bindings.ts` (M0-P3.20). |
| `npm run check:no-floats` | Verified 2026-12-24 (M0-P3.22): exit 0 on clean `core` (`14 Rust file(s) scanned, 0 float tokens`); exit 1 on a synthetic `f32`/`f64`/float-literal fixture (`6 violation(s)`); exit 0 on the clean fixture (`1 Rust file(s) scanned, 0 float tokens`). |
| `npm test` | Verified 2026-12-24 (M0-P3.22): exit 0 — `vitest run`, 3 files / 8 tests passed (`src/test/smoke.test.tsx` 2, `src/lib/i18n/i18n.test.tsx` 3, `src/lib/adapters/probe.test.ts` 3: ok/error/transport mapping). |
| `npm run test:watch` | `vitest` watch mode for local development (interactive; not run in verification). |
| `npm run build` | Verified 2026-12-24 (M0-P3.22): exit 0 — Next.js production build with static export, TypeScript checked, 4/4 static pages, `out/` emitted (see Build). |
| `cargo check --workspace --all-targets` | Verified 2026-12-24 (M0-P3.22): exit 0, no warnings. |
| `cargo fmt --check` | Verified 2026-12-24 (M0-P3.22): exit 0 (rustfmt 1.11.0-stable; `rustfmt.toml` `edition = "2024"`). |
| `cargo clippy -- -D warnings` | Verified 2026-12-21 (M0-P1.11): exit 0, no warnings (clippy 0.1.100; CI step form). |
| `cargo clippy --workspace --all-targets -- -D warnings` | Verified 2026-12-24 (M0-P3.22): exit 0, no warnings (`msrv = "1.95"`). |
| `cargo test` | Verified 2026-12-23 (M0-P3.20): exit 0 — all workspace members and doc-tests; app 3, core 80, db 20, 0 doc-tests. Same workspace run re-verified as `cargo test --workspace` on 2026-12-24. |
| `cargo test --workspace` | Verified 2026-12-24 (M0-P3.22): exit 0 — app 3 (`services::probe::tests`), core 80, db 20, 0 doc-tests. |
| `cargo test -p print-studio-core` | Verified 2026-12-24 (M0-P3.22): exit 0 — 73 unit tests + 2 `golden_v1` + 3 `golden_v2_fifo` + 2 `golden_v3_imposition` integration tests passed (`num` newtypes, `rounding` helpers, `operations`, `pricing`/`breakdown`, `imposition`, `stock::fifo`, `materials::roll`, V1/V2/V3 golden vectors); 0 doc-tests. |
| `cargo test -p print-studio-core --test golden_v1` | Verified 2026-12-21 (M0-P3.9): 2 passed (`v1_golden_vector_matches_prd`, `v1_is_identical_across_1000_runs`); re-verified in the combined golden run 2026-12-24 (2 passed). |
| `cargo test -p print-studio-core --test golden_v2_fifo` | Verified 2026-12-21 (M0-P3.10): 3 passed (`v2_fifo_golden_vector_matches_prd`, `v2_result_is_independent_of_lot_input_order`, `v2_estimate_and_variance_match_prd`); re-verified in the combined golden run 2026-12-24 (3 passed). |
| `cargo test -p print-studio-core --test golden_v3_imposition` | Verified 2026-12-21 (M0-P3.11): 2 passed (`v3_imposition_golden_vector_matches_prd`, `v3_result_is_identical_across_1000_runs`); re-verified in the combined golden run 2026-12-24 (2 passed). |
| `cargo test -p print-studio-core --test golden_v1 --test golden_v2_fifo --test golden_v3_imposition` | Verified 2026-12-24 (M0-P3.22): exit 0 — 2 + 3 + 2 passed. |
| `cargo test -p print-studio-db` | Verified 2026-12-24 (M1-P3.3): exit 0 — 25 unit tests (2 `connection::tests`: PRAGMAs on every opened connection + FK enforcement; 9 `migrations::tests`: SHA-256 vectors, ordered apply + checksum/`applied_at`, idempotent re-run, checksum mismatch, unknown/out-of-order applied versions, invalid sets, full rollback and recovery; 8 `backup::tests`: standalone consistent snapshot, restore + PRAGMA re-application, snapshot refresh + repeated restore, missing/corrupt snapshot, verify variants, live-DB path rejection, unnamed path; 3 `repositories::settings::tests`: PRD defaults + singleton, every §6.1 field round-trip + clearing, missing row + constraint failures; 3 `repositories::users::tests`: defaults + CRUD + lookups/list + uniqueness/constraint mapping, update + last login + disable + collision + missing, soft delete retaining row/FK history) + 3 integration tests (`tests/initial_schema.rs` 2: fresh apply/stable checksum/expected objects, core constraints/defaults; `tests/migration_failure.rs` 1); 0 doc-tests. |
| `cargo test -p print-studio-db repositories::settings` | Verified 2026-12-24 (M1-P3.2): exit 0 — 3 passed. |
| `cargo test -p print-studio-db repositories::users` | Verified 2026-12-24 (M1-P3.3): exit 0 — 3 passed. |
| `cargo test -p print-studio-db --test initial_schema` | Verified 2026-12-24 (M1-P3.1): exit 0 — 2 passed (`fresh_database_applies_initial_schema_with_expected_objects`, `schema_enforces_core_constraints_and_defaults`). |
| `cargo test -p print-studio-db --test migration_failure` | Verified 2026-12-24 (M0-P3.22): exit 0 — 1 passed (`failed_migration_restores_snapshot_and_previous_schema`). |
| `cargo test -p app` | Verified 2026-12-24 (M0-P3.22): exit 0 — 3 passed (`services::probe::tests`: trims message + counts unicode characters, rejects blank message with `PROBE_EMPTY_MESSAGE` serialized error, response serializes camelCase `charCount`). |
| `npm run bindings:generate` | Verified 2026-12-23 (M0-P3.20): exit 0 — `cargo run -p app --example export_bindings` writes `src/lib/bindings.ts`; identical SHA-256 on consecutive runs. Re-run via `npm run bindings:check` on 2026-12-24. |
| `npm run bindings:check` | Verified 2026-12-24 (M0-P3.22): exit 0 — regenerates `src/lib/bindings.ts` then `git diff --exit-code -- src/lib/bindings.ts` is clean (file is tracked). |
| `cargo run -p app --example export_bindings` | Verified 2026-12-24 (M0-P3.22): exit 0 — prints `wrote .../src/lib/bindings.ts` (direct form used by `bindings:generate`/`bindings:check`). |
| `git diff --exit-code -- src/lib/bindings.ts` | Verified 2026-12-24 (M0-P3.22): exit 0 after regeneration (clean tracked file). |

Frontend test stack (ADR-006): Vitest 5.1.2 + `@vitejs/plugin-react` 6.3.1 + jsdom 31.3.0 + React Testing Library 16.3.3 + `@testing-library/jest-dom` 8.0.0; config `vitest.config.mts` (`resolve.tsconfigPaths: true` native Vite 8 alias resolution, setup `src/test/setup.ts`, tests `src/**/*.test.{ts,tsx}`, no Vitest globals — import `describe`/`it`/`expect` from `vitest`).

PDF test corpus (M0-P3.16): `tests/fixtures/pdf/` — `manifest.json` (corpus v1, display-format rules, coverage matrix, AC-14 acceptance criteria), `fr_devis.json`, `ar_devis.json`, `bilingual_devis.json`, `bilingual_bl.json`, `bidi_stress.json` (18 probes), `numeric_formats.json`, `README.md`. Content-only (no production templates; drives the engine spike and later golden-image tests; ADR-003 selects Typst 0.15.1 for M2-P3.10). Reviewed 2026-12-22 against AC-14: JSON parses, manifest coverage matches fixture `covers`, all money/date/quantity/percentage display strings match the format rules (Western digits only), line totals sum to document totals, BL deposit + remaining equals total, bilingual devis contains the Arabic client name and Latin product code `Dibond 3mm`, RTL tables present in AR and bilingual fixtures, and no cost/margin keys exist.

## CI (GitHub Actions)

Workflow: `.github/workflows/ci.yml` (ADR-007). Runs on pushes to `main`, pull requests and manual dispatch on `windows-2025`, as two independent jobs (30-minute timeout each, `contents: read`, superseded runs cancelled by concurrency).

| Job | Steps |
| --- | --- |
| `frontend` | `actions/setup-node@v7` (`node-version: "26.13.1"`, `cache: npm`) → `npm ci` → `npm run typecheck` → `npm run lint` → `npm run check:no-floats` → `npm test` → `npm run build` |
| `rust` | `rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy` + `rustup default 1.100.1` → `cargo fmt --check` → `cargo clippy -- -D warnings` → `cargo run -p app --example export_bindings` → `git diff --exit-code -- src/lib/bindings.ts` → `cargo test` |

- The jobs share no files. Debug-profile clippy/test do not need `out/`: `tauri::generate_context!()` skips asset embedding when `dev` and `devUrl` are set (tauri-codegen 2.8.1, `src/context.rs:178`). Verified locally with `out/` removed and `cargo clean -p app`: `cargo clippy -p app` and `cargo test -p app` exit 0. Release/`tauri build` runs do need `out/` (`src/context.rs:187-190`); a future release-profile check needs `npm run build` in that job or an artifact handoff (new ADR).
- Only GitHub-owned actions (`actions/checkout@v7`, `actions/setup-node@v7`), pinned by major tag; toolchains pinned to exact versions; no secrets, no packaging/signing steps.
- Local equivalent (verified 2026-12-21 with `CI=true`): run the same commands in sequence locally (the two CI jobs run them in parallel). Results: `npm ci` 601 packages / 0 vulnerabilities; typecheck, lint, `check:no-floats` exit 0; Vitest 1 file / 2 tests; build 4/4 static pages; `rustup run 1.100.1 cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` exit 0. The local run uses `rustup run 1.100.1 ...` so the user's default toolchain is untouched; the workflow sets `rustup default` inside the ephemeral runner. Re-verified the current step set locally 2026-12-24 (`npm ci` 602 packages / 0 vulnerabilities; typecheck/lint/no-floats/test/build, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, bindings generation/diff, `cargo test --workspace` all exit 0).
- Workflow file is committed locally; first remote GitHub Actions run has not yet been observed (the agent does not push). Check the first Actions run after the next push.

## Scaffold Notes

- Frontend: `create-next-app@16.5.3` (`--ts --app --src-dir --tailwind --eslint --import-alias "@/*" --use-npm --disable-git --no-agents-md --no-agent-feedback`); import alias `@/*`; Tailwind v4 via `@tailwindcss/turbopack`.
- Root `AGENTS.md` conflict-check: `create-next-app .` refuses root containing `.agents/` and `AGENTS.md`, so scaffold was generated in a temp directory and copied in (same generated output).
- Next.js 16.5.3 `next dev` appends `<!-- BEGIN:nextjs-agent-rules -->` / upgrade reminders blocks to root `AGENTS.md` on each run (existing sections preserved).
- Tauri: `npx tauri init --ci --app-name print-studio --window-title "Print Studio" --frontend-dist "../out" --dev-url http://localhost:3000 --before-dev-command "npm run dev" --before-build-command "npm run build"` generated `src-tauri/` (Cargo package `app` / lib `app_lib`, edition 2024, rust-version 1.92, `tauri` 2.13.1, `tauri-build` 2.8.1, `tauri-plugin-log` 2.10.2). Bundle identifier is still the scaffold default `com.tauri.dev`; product identity/branding (Q2) is deferred to M5/v1.0, and unmodified `tauri build` rejects this default identifier (see Build).
