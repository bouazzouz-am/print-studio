# M0 Verification Gate (M0-P5.1)

- **Date:** 2026-12-24
- **Scope:** all M0 exit criteria and every check in `.agents/skills/tauri-nextjs-shadcn-architect/references/verification.md`.
- **Result:** **PASS** — clean checks pass, static export builds, Tauri dev and bundled production smokes pass, V1–V3 and migration restore pass, Arabic PDF result recorded, design locked. See caveats for packaging identity and remote CI below.

## Pre-handoff checklist (`references/verification.md`)

- [x] **Typecheck** — `npm run typecheck` exit 0 (`next typegen && tsc --noEmit`).
- [x] **Lint** — `npm run lint` exit 0 (ESLint clean, no warnings).
- [x] **Tests for changed logic** — `npm test` 3 files / 8 tests passed; Rust workspace 103 tests passed, 0 failed; golden V1–V3 2+3+2 passed; migration restore 1 passed.
- [x] **Frontend build** — `npm run build` exit 0; static export 4/4 pages.
- [x] **Rust** — `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy -- -D warnings`, `cargo test --workspace` all exit 0.
- [x] **Runtime** — `npm run tauri dev` CDP smoke pass and bundled `app.exe` production smoke pass; 0 console errors/uncaught exceptions; processes stopped and ports 3000/9222 freed.
- [x] **Phase end / release** — `npx tauri build --debug --no-bundle --config <temporary unique identifier>` exit 0 and bundled production start smoke passed. **Caveat:** plain `npm run tauri build` exits 1 because the committed scaffold identifier `com.tauri.dev` is rejected; product identifier/bundling belong to Q2/M5-P1.1 and v1.0.
- [x] **SOLID — S/O/L/I** — n/a for this gate: docs/verification only, no production source changed; M0 proof code was reviewed in its task cards.
- [x] **SOLID — D** — audit found no direct `invoke`/`fetch`/`@tauri-apps/api` usage in `src/` outside generated `src/lib/bindings.ts`; UI goes through the service adapter.
- [x] **No `any`, `@ts-ignore`, production `unwrap`/`expect`, magic values** — no `any`/`@ts-ignore`/`@ts-expect-error` matches in `src/` outside generated `bindings.ts`; no new Rust code this task. One pre-existing Tauri scaffold `expect` remains at `src-tauri/src/lib.rs:30` (app bootstrap; not introduced by the gate).
- [x] **`components/ui/` not hand-edited** — no changes during the gate; CLI-added files remain as generated.
- [x] **New dependency has an ADR** — no dependency changes in the gate; ADR-001 through ADR-008 are present in `docs/dev/decisions/`.
- [x] **Docs and `PROGRESS.md` updated** — `PROGRESS.md`, this evidence file, and task card updated; `docs/user/` unchanged (internal M0).

## Command and result table

Frontend and Rust checks ran after removing `.next/` and `out/` and running `npm ci`. Rust checks used a fresh temporary `CARGO_TARGET_DIR` so they were a cold build; the git-ignored repo `target/` had a locked stale artifact from an earlier run (not a source issue).

| Area | Command | Result |
| --- | --- | --- |
| Setup | `npm ci` | exit 0 — `added 602 packages, and audited 603 packages`, `found 0 vulnerabilities` |
| Typecheck | `npm run typecheck` | exit 0 — route types generated, TypeScript clean |
| Lint | `npm run lint` | exit 0 — ESLint clean |
| No-float | `npm run check:no-floats` | exit 0 — `14 Rust file(s) scanned, 0 float tokens` |
| Frontend tests | `npm test` | exit 0 — 3 files / 8 tests passed (`src/test/smoke.test.tsx` 2, `src/lib/i18n/i18n.test.tsx` 3, `src/lib/adapters/probe.test.ts` 3) |
| Static export | `npm run build` | exit 0 — compiled with Turbopack, TypeScript checked, 4/4 static pages generated; `out/` contains `index.html`, `404.html`, `_next/`; no `out/fr` or `out/ar` route prefixes |
| Bindings | `npm run bindings:check` | exit 0 — regenerated `src/lib/bindings.ts`; `git diff --exit-code` clean |
| Rust format | `cargo fmt --check` | exit 0 |
| Rust clippy (strict local form) | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 — cold build in fresh temp target (~2m 38s), no warnings |
| Rust clippy (CI form) | `cargo clippy -- -D warnings` | exit 0 — no warnings |
| Rust tests | `cargo test --workspace` | exit 0 — app 3, core 80 (73 unit + V1 2 + V2 3 + V3 2), db 20 (19 unit + `migration_failure` 1), 0 doc-tests; 0 failed |
| V1–V3 golden tests | `cargo test -p print-studio-core --test golden_v1 --test golden_v2_fifo --test golden_v3_imposition` | exit 0 — V1 2 passed, V2 3 passed, V3 2 passed |
| Migration restore | `cargo test -p print-studio-db --test migration_failure` | exit 0 — 1 passed (`failed_migration_restores_snapshot_and_previous_schema`) |
| Tauri dev runtime | `npm run tauri dev` + CDP smoke (`m0-p321-smoke.mjs`) | exit 0 — page `Print Studio` at `http://localhost:3000/`; probe success `Dibond 3mm` / `10`; AR/RTL `lang=ar dir=rtl`; blank input → `PROBE_EMPTY_MESSAGE`; `plugin:window|get_all_windows` denied (`window.get_all_windows not allowed`); 0 console errors/exceptions; expected desktop dev has no CSP header on external `devUrl` |
| Plain Tauri build | `npm run tauri build -- --debug --no-bundle` | exit 1 — `You must change the bundle identifier ... com.tauri.dev is not allowed` (open product identifier issue; not a regression) |
| Bundled debug build | `npx tauri build --debug --no-bundle --config <temp config with com.printstudio.m0proof>` | exit 0 — ran `npm run build` (4/4 static pages) and built bundled `app.exe` in the temp target |
| Bundled production runtime | launch bundled `app.exe` with WebView2 CDP + `m0-p321-prod-smoke.mjs` | exit 0 — `http://tauri.localhost/`; bundled `/_next/static/*` assets loaded; CSP header present with strict directives + 18 Tauri-injected `sha256-...` script hashes; injected inline `<script>` blocked (`script-src-elem`); `fetch('https://example.com/')` blocked (`connect-src`); probe success and `PROBE_EMPTY_MESSAGE` through adapter; core window command denied; 0 console errors/exceptions |
| PDF Arabic spike | `cargo run --offline` in `spikes/pdf/typst-spike` | exit 0 — 6 PDFs written (`fr_devis`, `ar_devis`, `bilingual_devis`, `bilingual_bl`, `bidi_stress`, `numeric_formats`); corpus 6 JSON files parse |
| Design lock | inspect `docs/dev/design.md` | #1 **Atelier Clair**, locked 2026-12-21 (M0-P2.2); preview directories absent |
| Security baseline | inspect `src-tauri/capabilities/default.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` | `permissions: []`, windows `["main"]`; only `tauri-plugin-log` declared; strict CSP map; no `devCsp` |
| Static/server audit | search `src/`, `out/` | 0 route handler files, 0 `use server` directives; no direct `invoke`/`fetch` outside generated bindings; no `any`/`@ts-ignore` outside generated bindings |
| Diff hygiene | `git diff --check` | exit 0 |

## M0 exit criteria

| Criterion | Evidence | Status |
| --- | --- | --- |
| PDF/Arabic go-no-go with golden output | `docs/dev/spikes/pdf-arabic.md` (AC-14, corpus v1): Typst 0.15.1, laminapdf 0.9.0, printpdf 0.14.0 PASS all five criteria; krilla 0.8.2 FAIL (no bidi/RTL); `ADR-003` accepted selects Typst 0.15.1; `typst-spike` re-run 2026-12-24 wrote all 6 PDFs | PASS |
| Verified check pipeline | Frontend + Rust checks above all exit 0; CI local equivalent matches `.github/workflows/ci.yml`; remote GitHub Actions run not yet observed (local commits unpushed) | PASS locally (remote CI run pending) |
| V1–V3 tests passing | V1 2 passed (P_final 510 000 c, margin 2176 bp, 1000-run determinism); V2 3 passed (FIFO 480 000 + 100 000 = 580 000 c, order independence, estimate/variance); V3 2 passed (42 base, 44 after 3% waste, 46 total, 1000-run determinism) | PASS |
| Migration backup/restore harness proven | `cargo test -p print-studio-db` 19 unit + 1 integration passed, including `failed_migration_restores_snapshot_and_previous_schema` (snapshot restored, v1 data/schema intact, PRAGMAs re-applied, forward recovery) | PASS |
| Design locked before Phase 3 work | `docs/dev/design.md` locks #1 Atelier Clair (2026-12-21); preview artifacts removed; no locale route prefixes | PASS |
| Static export builds / Tauri smoke runs | `npm run build` 4/4 static pages; dev CDP smoke and bundled production smoke both exit 0; capability allowlist and strict CSP verified in bundled build | PASS |

## Notes and follow-ups

- **Bundle identifier:** committed `src-tauri/tauri.conf.json` still has scaffold `com.tauri.dev`, so plain `npm run tauri build` is rejected. The gate used a temporary local CLI override only; no product identifier decision was made. Resolve at Q2/M5-P1.1 (or earlier) before installer/packaging work.
- **Release packaging:** M0 proves a bundled debug app (`--debug --no-bundle`), not Windows MSI/NSIS installers or signing; those remain M5/v1.0 tasks.
- **Remote CI:** `.github/workflows/ci.yml` has not run on GitHub yet because local commits have not been pushed; check the first run after push.
- **PDF production integration:** spike evidence and ADR-003 select the engine; production templates/PDF dependencies start at M2-P3.10, not in M0.
- **Gate review:** M1 tasks were not started; await review of these gate results before M1-P3.1.
