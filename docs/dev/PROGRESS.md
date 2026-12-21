# Progress

Current: M0 (Spikes) — P3 Logic (M0-P3.6 done)
Next: M0-P3.7 — Implement sheet imposition calculation
Locked design: #1 Atelier Clair (2026-12-21, `docs/dev/design.md`)

## Milestones

| Milestone | Theme | Task cards | Status |
| --- | --- | --- | --- |
| M0 | Spikes | [M0-spikes.md](../tasks/M0-spikes.md) | in progress |
| M1 | Engine | [M1-engine.md](../tasks/M1-engine.md) | todo |
| M2 | Quoting | [M2-quoting.md](../tasks/M2-quoting.md) | todo |
| M3 | Production | [M3-production.md](../tasks/M3-production.md) | todo |
| M4 | Setup & Safety | [M4-setup-safety.md](../tasks/M4-setup-safety.md) | todo |
| M5 | Pilot | [M5-pilot.md](../tasks/M5-pilot.md) | todo |
| v1.0 | Release | [v1.0-release.md](../tasks/v1.0-release.md) | todo |

## M0 Task List

| Task | Title | Status | Verified |
| --- | --- | --- | --- |
| M0-P1.1 | Create `docs/dev/PROGRESS.md` | done | yes — reviewed against `references/docs-structure.md` template |
| M0-P1.2 | Record toolchain versions and official docs in `docs/dev/references.md` | done | yes — versions verified via CLI; docs URLs HTTP 200 (2026-12-21) |
| M0-P1.3 | Write ADR-001 for SQLite data-access/migration library | done | yes — ADR-001 accepted (rusqlite 0.44.0 + first-party migration runner; sources checked 2026-12-21) |
| M0-P1.4 | Write ADR-002 for typed Rust→TS bindings generator | done | yes — ADR-002 accepted (tauri-specta 2.0.0-rc.30 + specta 2.0.0-rc.29 + specta-typescript 0.0.16 pinned; sources checked 2026-12-21) |
| M0-P1.5 | Scaffold Next.js App Router frontend with official scaffolder | done | yes — `create-next-app@16.5.3` (App Router, src, TS, Tailwind, ESLint, npm); `npm run build` pass (4/4 static pages); `next dev` smoke HTTP 200 on :3123; npm selected in ADR-004 |
| M0-P1.6 | Scaffold Tauri app with official CLI and configure `frontendDist` | done | yes — `@tauri-apps/cli` 2.13.1, `tauri init --ci` (`frontendDist: "../out"`, `devUrl: http://localhost:3000`, beforeDev/Build `npm run dev`/`npm run build`); `npm run tauri dev` compiled 345 crates in 3m24s, opened "Print Studio" window, Next `GET / 200`; processes stopped cleanly |
| M0-P1.7 | Configure Next.js static export | done | yes — `next.config.ts` `output: "export"` + `images.unoptimized: true`; `npm run build` exit 0, 4/4 static pages, `out/index.html` + `404.html` + `_next/` present; no Server Actions/server route handlers found in `src/` |
| M0-P1.8 | Create Rust workspace skeleton | done | yes — root `Cargo.toml` (resolver 3, members `core`/`db`/`src-tauri`); `core` zero-dependency, `db` rusqlite 0.44.0 `bundled`+`backup`; module stubs created; `cargo check --workspace --all-targets` and `cargo test --workspace` exit 0; single root `Cargo.lock` |
| M0-P1.9 | Initialize shadcn/ui via CLI and configure MCP server | done | yes — `shadcn@4.24.1 init -d --rtl --pointer --no-monorepo` (base-nova/Base UI, `rtl: true`, neutral, CSS vars) created `components.json`, `src/components/ui/button.tsx`, `src/lib/utils.ts`, updated `src/app/globals.css`; MCP `shadcn` configured in `opencode.json` and `opencode mcp list` shows connected (7 tools; registry search works); `npx next typegen` + `npx tsc --noEmit` exit 0; `npx eslint src` exit 0; `npm run build` exit 0 (4/4 static pages, `out/`) |
| M0-P1.10 | Configure frontend scripts for typecheck, lint, build, test | done | yes — `npm run typecheck` (`next typegen && tsc --noEmit`) exit 0; `npm run lint` (`eslint .`, ignores for `target/**`, `src-tauri/target/**`, `coverage/**`) exit 0 clean; `npm test` (`vitest run`, ADR-006) 1 file / 2 tests passed; `npm run build` exit 0 (4/4 static pages, `out/`) |
| M0-P1.11 | Configure Rust workspace fmt, clippy, test commands | done | yes — root `rustfmt.toml` (`edition = "2024"`) + `clippy.toml` (`msrv = "1.92"`); `cargo fmt --all` formatted Tauri scaffold files (2-space → 4-space); `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` all exit 0 (0 tests) |
| M0-P1.12 | Add Windows CI workflow running configured checks | done | yes — `.github/workflows/ci.yml` (`windows-2025`, independent `frontend` + `rust` jobs, `actions/checkout@v7` + `actions/setup-node@v7`, Node 26.13.1, Rust 1.100.1 via rustup; ADR-007); YAML valid (`yaml` 2.9.1); local equivalent (same commands, `CI=true`) all exit 0: `npm ci` 601 pkgs/0 vulns, typecheck, lint, Vitest 1 file/2 tests, build 4/4 pages, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`; remote Actions run not yet observed (not pushed) |
| M0-P1.13 | Write initial `docs/dev/architecture.md` | done | yes — expanded `docs/dev/architecture.md` (system shape, layer table with allowed/forbidden dependencies, IPC/typed-bindings contract, persistence/integrity contracts, frontend boundaries, module map, decisions in force, enforcement checks); reviewed against PRD §5.1 and skill §5, no contradictions; referenced paths verified |
| M0-P2.1 | Draft 10 distinct design proposals and STOP | done | yes — `docs/dev/design-matrix.md` created with 10 text-only proposals; self-check confirms every pair differs on layout, theme and type (≥3 axes) and density/shape add separation; all buildable with shadcn/ui + theme variables, contrast rules stated, ends with required pick line |
| M0-P2.1a | Preview design proposal #1 (Atelier Clair) | done | yes — `/preview/atelier-clair` static route (5/5 pages on build); shadcn `table`/`badge`/`input`/`separator` added via CLI; light+dark tokens scoped to `.atelier-clair`; browser smoke at 800 px: no horizontal overflow, 0 console errors; typecheck/lint/test/build exit 0 |
| M0-P2.1b | Preview design proposal #3 (Cartouche) | done | yes — `/preview/cartouche` static route (6/6 pages on build); shadcn `tabs` added via CLI; master-detail 2-pane, serif/Naskh headings, registration red, 0 radius, light+dark tokens scoped to `.cartouche`; browser smoke at 800 px: tabs switch (Aperçu/Calcul/Conditions/Historique), light+dark, no horizontal overflow, 0 console errors; typecheck/lint/test/build exit 0 |
| M0-P2.1c | Preview design proposal #8 (Contraste Max) | cancelled | not built — user stopped previews and picked design #1 (M0-P2.2) |
| M0-P2.2 | Lock chosen design in `docs/dev/design.md` | done | yes — `docs/dev/design.md` locks user pick #1 Atelier Clair (2026-12-21): light/dark tokens + measured contrast (all pairs pass; borders strengthened to ≥ 3:1), fonts IBM Plex Sans / Plex Sans Arabic (OFL 1.1 verified, local WOFF2 via `next/font/local` planned), radius 6 px, 36 px rows, shell, component + RTL rules; preview artifacts `src/app/preview/**` + `src/features/design-preview/**` removed; typecheck/lint/test/build exit 0 (4/4 static pages) |
| M0-P3.1 | Define core numeric newtypes | done | yes — `core/src/num.rs`: `Centimes(i64)`, `BasisPoints(i32)`, `Millimetres(i64)`, `MilliUnits(i64)`, `MilliCentimes(i64)` with `ZERO`/`MIN`/`MAX`, `new`/`raw`/`is_zero`, checked add/sub/mul/neg, `From` conversions, 9 unit tests (boundaries, overflow, negatives); re-exported from `core/src/lib.rs`; `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test -p print-studio-core` (9 passed) exit 0 |
| M0-P3.2 | Implement integer rounding helpers in core | done | yes — `core/src/rounding.rs`: `div_round_half_up` (half-up, negative ties away from zero), `div_ceil`, `div_floor`, `round_to_step`, `mul_div_round_half_up`, `mul_div_ceil`; checked `i128` intermediates, `None` on division by zero/overflow; 9 unit tests (ties, negatives, ceil/floor, PRD V1/V3 formulas, i128 boundaries, consistency grid); re-exported from `core/src/lib.rs`; `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test -p print-studio-core` (18 passed) exit 0 |
| M0-P3.3 | Add no-float enforcement for `core` | done | yes — `scripts/check-no-floats.mjs` scans `core/**/*.rs` (comments/string/char literals stripped) for `f32`/`f64` tokens and float literals; `npm run check:no-floats` added to `package.json`; CI `frontend` job step added; verified clean core exit 0 (3 files, 0 float tokens), synthetic violation fixture exit 1 (6 violations), comment/string fixture exit 0; `npm run lint`/`typecheck`/`test` exit 0 |
| M0-P3.4 | Implement roll-material consumption calculation | done | yes — `core/src/materials/roll.rs` (`calculate_roll`, `RollInput`, `RollBreakdown`, `RollPolicy::{FullWidth,ExactArea}`, `RollError::{PieceTooWide,InvalidInput,Overflow}` + `code()`): printable width `P=R-2m`, both orientations with min-L choice (tie not rotated), `n_across`, `rows`, `L`, waste `L_billed`, exact-area equivalent length, cost, `PIECE_TOO_WIDE`; 9 unit tests incl. V1 (rotated, 6020 mm, 301 000 c full-width / 3750 mm, 187 500 c exact-area), waste, tie, boundaries, invalid/overflow; `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test -p print-studio-core` (27 passed), `npm run check:no-floats` exit 0 |
| M0-P3.5 | Implement operation cost calculation and printed-area helper | done | yes — `core/src/operations.rs`: `area_milli_m2` (`ceil(w×h×qty/1000)`), `printed_area_milli_m2` (× sides), `perimeter_milli_m`, `length_milli_m`, `operation_units`, `calculate_operation` (`OperationInput`/`OperationBreakdown`, `UnitsRule::{PrintedArea,PerPiece,PerimeterM,LengthM,Hours,Fixed}` + `code()`, `OperationError::{InvalidInput,Overflow}` + `code()`); `max(round_half_up(units_milli×rate_c/1000), min_charge_c)` with `min_charge_applied`; 10 unit tests incl. V1 print 90 000 c + finish 8 000 c, double-sided ×2, rounding half-up, min charge, fixed, invalid/overflow, monotonicity; `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test -p print-studio-core` (37 passed), `npm run check:no-floats` (6 files, 0 float tokens) exit 0 |
| M0-P3.6 | Implement pricing pipeline steps 1–7 and margin-floor calculation | done | yes — `core/src/breakdown.rs` (`PricingInput`, `PricingBreakdown` with all inputs + intermediates, `VolumeTier`/`VolumeTierMode`, `ClientAdjustment`, `ManualDiscount`) + `core/src/pricing.rs` (`calculate_price`, `markup`, `effective_margin_bp`, `is_below_margin_floor`, `PricingError::{InvalidInput,TierNotApplicable,Overflow}` + `code()`): steps 1–7 (base cost, markup, volume tier unit_price/margin, client discount/lower-only margin override, manual percent/fixed discount, min charge, rounding 5000/10000/none), override replaces P_final, floor formula `floor((P_final−C_line)×10000/P_final)` + below flag; 16 unit tests incl. V1 399000→538650→511718→510000 and 2176 bp, 1000-run determinism, tier boundaries, override/floor, invalid/overflow; `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test -p print-studio-core` (53 passed), `npm run check:no-floats` (8 files, 0 float tokens) exit 0 |
| M0-P3.7 | Implement sheet imposition calculation | todo | — |
| M0-P3.8 | Implement FIFO lot consumption function in core | todo | — |
| M0-P3.9 | Add V1 golden-vector regression test | todo | — |
| M0-P3.10 | Add V2 FIFO golden-vector test | todo | — |
| M0-P3.11 | Add V3 imposition golden-vector test | todo | — |
| M0-P3.12 | Implement SQLite connection factory with required PRAGMAs | todo | — |
| M0-P3.13 | Implement forward-only migration runner | todo | — |
| M0-P3.14 | Implement pre-migration DB snapshot/restore helper | todo | — |
| M0-P3.15 | Add migration-failure restore test | todo | — |
| M0-P3.16 | Create fixed Arabic/FR/bilingual PDF test corpus fixtures | todo | — |
| M0-P3.17 | Run PDF engine candidate spike against corpus | todo | — |
| M0-P3.18 | Write ADR-003 selecting the PDF engine | todo | — |
| M0-P3.19 | Build client-side i18n proof (FR/AR RTL) | todo | — |
| M0-P3.20 | Configure typed bindings generator and sample command types | todo | — |
| M0-P3.21 | Add minimal Tauri capability allowlist and strict CSP proof | todo | — |
| M0-P3.22 | Update `docs/dev/workflows.md` with verified M0 commands | todo | — |
| M0-P5.1 | Run M0 verification gate | todo | — |

## Open Issues / Blockers

- Design gate: **locked** — user picked #1 Atelier Clair (2026-12-21, M0-P2.2); binding contract in `docs/dev/design.md`. Previews #1 (Atelier Clair) and #3 (Cartouche) were built and reviewed; #8 was not built (user stopped previews). All preview artifacts (`src/app/preview/**`, `src/features/design-preview/**`) are removed. `docs/dev/design-matrix.md` keeps the 10 proposals. The app theme/fonts in `src/app/globals.css` + `src/app/layout.tsx` are still the provisional shadcn `nova`/Geist setup; the locked tokens and bundled IBM Plex fonts are applied at the app-shell task (M2-P4.2).
- Fonts for the locked design: IBM Plex Sans + IBM Plex Sans Arabic, SIL OFL 1.1 (license verified 2026-12-21), to be committed as local WOFF2 with the OFL license text and loaded via `next/font/local` at M2-P4.2 (no build-time network).
- CI workflow (`.github/workflows/ci.yml`) has not run on GitHub yet; it is uncommitted and unpushed. Confirm the first remote run (or push to trigger it) before relying on CI as a gate.
- shadcn RTL guide requires `DirectionProvider` + `lang`/`dir` on `<html>`; deferred to the locale/i18n task (`direction` component not installed yet).
- Frontend scaffold (Next.js 16.5.3 App Router in `src/`, npm/`package-lock.json`, ADR-004) and Tauri shell (`src-tauri/`, Tauri 2.13.1, `@tauri-apps/cli` 2.13.1) exist; static export is configured (`output: "export"` → `out/`). Root Cargo workspace joins `core` (pure domain, no deps), `db` (rusqlite 0.44.0), and `src-tauri`, with one root `Cargo.lock` and `target/`. Verified commands: `npm ci`, `npm run build`, `npm run dev`, `npm run tauri dev`, `npm run typecheck`, `npm run lint`, `npm test`, `cargo check --workspace --all-targets`, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (documented in `docs/dev/workflows.md`). `tauri build` not yet exercised. CI: `.github/workflows/ci.yml` added at M0-P1.12 (GitHub Actions `windows-2025`, ADR-007), verified by local equivalent only; the first remote run happens after the next push. shadcn/ui initialized (`components.json`, Base UI per ADR-005, `button` generated by CLI) and the `shadcn` MCP server is configured in `opencode.json` and connected. Architecture contract: `docs/dev/architecture.md` (expanded at M0-P1.13).
- Q2 (product name), Q6 (licensing), Q7 (DB encryption v1.1) remain non-blocking open decisions per PRD §17.3.
