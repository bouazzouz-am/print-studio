# Architecture

Status: initial architecture, expanded at M0-P1.13 (2026-12-21) from the M0-P1.8 skeleton; update it as features land. If this file and `docs/PRD.md` (v1.0, locked) disagree, the PRD wins; execution rules come from `.agents/skills/tauri-nextjs-shadcn-architect/SKILL.md`. Task state lives in `docs/dev/PROGRESS.md`.

## 1. System shape

One installation = one agency = one local SQLite database in the user data directory. The app is fully offline: no Node runtime/sidecar, no local HTTP port, no network calls.

```
Windows desktop app (Tauri 2.13.1, WebView2)
┌─────────────────────────────────────────────────────────────────┐
│ WebView: Next.js static export (`out/`) + shadcn/ui + i18n      │
│   no SSR, no Server Actions, no server route handlers           │
└──────────────────────────┬──────────────────────────────────────┘
                           │ typed Tauri commands (generated TS bindings, ADR-002)
┌──────────────────────────▼──────────────────────────────────────┐
│ src-tauri (crate `app`)                                         │
│   commands/  thin IPC entrypoints (parse, auth context, map)    │
│   services/  orchestration, transactions, permissions, DTOs     │
│   models/    IPC DTOs, role-specific (serde)                    │
│   errors/    typed, serializable errors                         │
└──────────┬───────────────────────────────┬──────────────────────┘
           │ uses                          │ uses
┌──────────▼────────────┐      ┌───────────▼─────────────────────┐
│ core (pure Rust)      │      │ db (SQLite via rusqlite)        │
│ rounding, costing,    │      │ connection PRAGMAs, forward-only│
│ pricing, stock/FIFO,  │      │ migrations + snapshots,         │
│ imposition, numbering,│      │ repositories, transactions      │
│ permissions, audit    │      │                                 │
└───────────────────────┘      └─────────────────────────────────┘
```

`core` and `db` are siblings under `src-tauri` services and do not depend on each other (PRD §5.1's stacked diagram is conceptual layer order, not an edge between `core` and `db`; PRD §5.1 states `core` has no DB dependency).

## 2. Layers, responsibilities and allowed dependencies

| Layer / path | Package / artifact | Responsibility | May depend on | Must not |
| --- | --- | --- | --- | --- |
| Frontend | `src/` → static export `out/` | UI, client-side i18n, view models, calls services through adapters | generated bindings only inside `src/lib/` adapters | SSR/server features, `invoke`/`fetch` outside `src/lib/` adapters, business rules, cost/margin hiding as a security control |
| Commands | `src-tauri/src/commands/` | Parse input, obtain session/role context, call a service, map errors | `services`, `models`, `errors` | SQL, business rules, direct `db` calls |
| Services | `src-tauri/src/services/` | Orchestrate `core` + `db`, own transaction boundaries, enforce permissions, select role-specific DTOs, write audit entries | `core`, `db`, `models`, `errors` | UI types, raw rusqlite types in IPC signatures |
| Models | `src-tauri/src/models/` | IPC request/response DTOs (serde), separate shapes per role | `serde` | Persistence row types from `db` |
| Errors | `src-tauri/src/errors/` | Typed serializable error codes + safe messages | `serde` | Panics, `unwrap`/`expect` in production paths, leaking costs/hashes/paths |
| `core` | `core/` → `print-studio-core` | Pure deterministic domain logic | nothing (no workspace crate, no Tauri, no rusqlite, no I/O) | DB access, serialization/IPC concerns, floats in money/qty/percent paths |
| `db` | `db/` → `print-studio-db` | SQLite access: connection PRAGMAs, migrations, snapshots/restore, repositories, transaction helpers | `rusqlite` 0.44.0 + `sha2` 0.11.3 (ADR-001, ADR-008) | Tauri/UI types, business rules, returning rows straight to IPC, depending on `core` |

Detailed responsibilities:

- **`core`** — numeric newtypes and half-up/away-from-zero rounding helpers; roll-material and sheet-imposition consumption; operation costs; pricing pipeline steps 1–7 and margin floor; FIFO lot allocation; document-numbering allocation rules; permission matrix and role guards (PRD §2.1); audit hash-chain rules. Deterministic and unit/property/golden-tested (V1–V3, PRD §7.9). Integers only: money `i64` centimes, percents `i32` basis points, dimensions `i64` mm, quantities `i64` milli-units, unit cost `i64` milli-centimes; intermediates in `i128`; half-up rounding. Returns typed domain errors (e.g. `PIECE_TOO_WIDE`).
- **`db`** — SQLite only. Every connection sets `journal_mode=WAL`, `foreign_keys=ON`, `synchronous=FULL`. First-party forward-only migration runner: compile-time-embedded SQL applied in ascending version order, one transaction covering the pending set and its `schema_migrations` (`version`, `name`, `applied_at`, `checksum`) rows; startup verifies applied versions form a prefix of the embedded set and that SHA-256 checksums still match, aborting on an edited, missing, or out-of-order migration. Pre-migration snapshot helper (`create_snapshot`/`restore_snapshot`/`verify_snapshot`): online backup API copy to a temporary sibling, `PRAGMA integrity_check`, atomic rename, and verified restore that re-applies the mandatory PRAGMAs; restore-on-failure wiring lands at M0-P3.15. Repositories with explicit SQL, plain row records in primitive types; services convert rows ↔ `core` inputs ↔ `models` DTOs. Because `db` does not import `core`, domain types never leak into persistence signatures.
- **`src-tauri` (`app`)** — thin command layer over services (skill §5): each command validates input, reads the session/role, calls one service, maps the result or error. `commands/` holds no SQL and no business rules. Services open one transaction per state-changing operation, invoke `core` for calculations and rules, persist through `db` repositories, append audit entries, and return the DTO allowed for the caller's role. Tauri setup (`lib.rs`) registers plugins and commands; capabilities stay minimal (`src-tauri/capabilities/default.json`).
- **Frontend** — see §5.

Dependency rules (enforced by review and checks in §8):

- `core` → nothing; `db` → `rusqlite` + `sha2` only; `src-tauri` → `core`, `db`, Tauri; frontend → adapters in `src/lib/` only.
- Features never import each other's internals; shared UI moves to `src/components/`, shared logic to `src/lib/`.
- Pure rules live in `core` as I/O-free functions; services depend on those rules and call `db` repository functions, the concrete persistence adapters at the edge. Where a boundary needs substitution (tests, backup/restore), it is expressed as a trait owned by the consuming layer with the concrete implementation injected at startup (skill §4 D).

## 3. IPC and typed-bindings contract (ADR-002)

Flow for one operation:

1. Rust command in `commands/` carries `#[tauri::command]` and is registered on the tauri-specta builder (`collect_commands!` in `src-tauri/src/bindings.rs`); DTOs live in `models/` and derive `specta::Type`. The same builder supplies `invoke_handler()` to the Tauri app in `src-tauri/src/lib.rs`. Installed at M0-P3.20 with tauri-specta 2.0.0-rc.30, specta 2.0.0-rc.29 and specta-typescript 0.0.16 exact-pinned (ADR-002).
2. The generator emits TypeScript bindings to `src/lib/bindings.ts` via `src-tauri/examples/export_bindings.rs`. Regenerate with `npm run bindings:generate`; verify drift with `npm run bindings:check` (generator + `git diff --exit-code -- src/lib/bindings.ts`; the CI `rust` job runs the same check). The generated file is committed, excluded from ESLint (its runtime helper contains `any` produced by the generator), and never hand-edited.
3. A `src/lib/` adapter implements the feature's service interface and is the only code that imports the generated bindings or reaches Tauri (proof at M0-P3.20: `src/lib/services/probe.ts` contract, `src/lib/adapters/probe.ts` adapter). Generated bindings import the official `@tauri-apps/api` 2.13.0 package (`invoke`); no third-party runtime library is added.
4. Feature code calls the service interface: `component → hook → service interface → adapter in src/lib/`. Hooks/services/stores own side effects; components stay presentational where possible (proof at M0-P3.20: `src/features/bindings-proof/`).

Contract rules:

- Command arguments and results are serde DTOs from `src-tauri/src/models/`; commands return `Result<T, E>` with `E` from `src-tauri/src/errors/`. rusqlite types and `db` row structs never appear in a command signature.
- Wire shape fixed at M0-P3.20: DTO fields are `camelCase` (`#[serde(rename_all = "camelCase")]`); errors are `CommandError { code: ErrorCode, message }` with `ErrorCode` serialized `SCREAMING_SNAKE_CASE` and a safe message. The generator uses `ErrorHandlingMode::Result`, so generated commands resolve to `{ status: "ok", data: T } | { status: "error", error: CommandError }` (JavaScript/transport `Error` instances still throw). Adapters translate this union into the service contract; transport failures map to the adapter's `IPC_UNAVAILABLE` code. The frontend does not guess Rust field names.
- specta-typescript rejects 64-bit integer fields (`i64`/`u64`) by default because JS numbers lose precision past 2^53; future money/quantity DTOs must declare an explicit reviewed mapping (`#[specta(type = ...)]`, string or bigint) instead of disabling the check.
- **Authorization is in Rust.** Every command obtains session/role context; services check the PRD §2.1 capability through `core` guards and select a role-specific DTO. For Commercial and Opérateur, cost and margin fields are *absent* from the serialized payload (separate DTO structs, never `null`, never hidden only in the UI). UI role gating is convenience; serialization tests prove absence.
- Errors carry a stable code and a safe message; the UI maps codes to localized catalog text. No costs, hashes, SQL, or filesystem paths in error payloads.
- Events (if added later) go through the same generator; no ad-hoc untyped event names.

## 4. Persistence and integrity contracts

- SQLite via `db` only (ADR-001): WAL, `foreign_keys=ON`, `synchronous=FULL`; each state-changing operation runs in one transaction owned by the service layer (`db` repositories receive the connection/transaction handle).
- Migrations are forward-only, versioned, embedded at compile time, and run at startup after an automatic pre-migration snapshot; on failure the snapshot is restored and the UI receives a clear error (PRD §5.2). Each run is one transaction, so a failed migration leaves no partial schema or bookkeeping row. An applied migration is immutable: its SHA-256 checksum is verified on every startup, and a changed, missing, or out-of-order version aborts startup instead of guessing. Snapshots use SQLite's online backup API (`rusqlite` `backup`): `create_snapshot` copies to a temporary sibling file, verifies it with `PRAGMA integrity_check`, then renames it atomically over the target; `restore_snapshot` verifies the snapshot before touching live data, restores, re-applies WAL/`foreign_keys`/`synchronous`, and re-checks integrity. Snapshots are plain SQLite files (no `.pdbak`, encryption, or scheduling).
- Document numbers are gap-free and assigned at issue inside the issuing transaction, protected by the high-water-mark sidecar across restores. Issued documents/PDFs are write-once (reprint reads the stored blob and verifies its hash). Quote revisions are immutable once status ≥ `envoye`; edits fork a new revision. Payments are voided by keeping the row with reason.
- Every priced quote line persists full inputs and intermediates in its `breakdown` JSON; cost/margin visibility per role follows §3.
- Documents (devis, BC, BL) never show cost or margin. PDF rendering is a Rust-side service concern; ADR-003 selects Typst 0.15.1 (`typst`/`typst-layout`/`typst-pdf`, exact pins) behind a thin adapter in `src-tauri/src/services/pdf/` after the M0 Arabic spike (M0-P3.17–18); the dependency is first added at M2-P3.10. Fixed content-only PDF corpus at `tests/fixtures/pdf/` (M0-P3.16): FR, AR and bilingual devis, bilingual BL with deposit/reste à payer, 18 bidi stress probes, exact numeric-format probes, manifest with coverage matrix and AC-14 acceptance criteria; drives the engine spike and later golden-image tests (PRD §15).
- Backups (`.pdbak`) and restore are implemented in Rust behind services; restore validates checksum/schema, shows date/counts, requires Gérant confirmation, applies the numbering sidecar, and warns on gaps/older data. Nothing in the frontend reads or writes database files directly.

## 5. Frontend boundaries

- `src/app/` — route segments only; compose features. Static export only (`output: "export"`, `images.unoptimized: true` → `out/`): no SSR, Server Actions, server-dependent route handlers, `cookies`/`headers`, ISR, redirects/rewrites, or dynamic routes without `generateStaticParams`. Tauri bundles `out/`; there is no local HTTP port.
- `src/features/<name>/` — `components/`, `hooks/`, `services/` (interface), `types.ts`, `schemas.ts`. Each feature owns its slice; no cross-feature internal imports.
- `src/components/ui/` — shadcn/ui output generated by the CLI (Base UI per ADR-005), never hand-edited. `src/components/` holds shared compositions of `ui/`. Theme through CSS variables and the locked design tokens (`docs/dev/design.md`, #1 Atelier Clair, locked 2026-12-21).
- `src/lib/` — pure utilities (`cn` in `utils.ts`), typed IPC service adapters and generated bindings, formatters (money `12 500 DA`, dates `DD/MM/YYYY`, Western digits), search normalization (Arabic + FR accent-insensitive), config.
- **Data access rule:** UI never calls `invoke` or `fetch` directly. Component → hook → service interface → adapter in `src/lib/` → generated binding → Tauri command.
- **i18n:** client-side provider with per-user FR/AR and RTL, bundled catalogs, no locale route prefixes. M0-P3.19 proof at `src/lib/i18n/`: `I18nProvider`/`useI18n`, bundled FR/AR catalogs (proof keys only), preference persisted in `localStorage` (`print-studio.locale`), `<html lang dir>` updated, shadcn/Base UI `DirectionProvider` wired; proof page uses logical properties and isolates numbers/codes with `<bdi dir="ltr">`; Western digits only. Full catalog and real per-user setting wiring land at M2-P3.15 (accounts later). Document language (FR/AR/bilingual) is a separate per-document setting handled by the Rust PDF side.
- **Types:** TypeScript `strict`, no `any`/`@ts-ignore`; validate external data at the boundary (`unknown` + schema). Import alias `@/*` → `src/*`.
- Tests (ADR-006): Vitest + jsdom + React Testing Library, `src/**/*.test.{ts,tsx}`, run by `npm test`; component/hook/service tests live with their feature. E2E (Playwright per PRD §13) is added with its first card.
- Language/locale, role-gated navigation, and loading/empty/error states are mandatory for every async screen (PRD §10, §12; M2-P4.x).

## 6. Module map (current state at M0-P3.20)

| Path | Current state | Planned (task) |
| --- | --- | --- |
| `core/src/lib.rs`, `core/src/num.rs`, `core/src/rounding.rs`, `core/src/operations.rs`, `core/src/breakdown.rs`, `core/src/pricing.rs`, `core/src/imposition.rs`, `core/src/materials/roll.rs`, `core/src/stock/fifo.rs` | crate docs + `#![forbid(unsafe_code)]`, re-exports; integer newtypes `Centimes`/`BasisPoints`/`Millimetres`/`MilliUnits`/`MilliCentimes` with checked arithmetic (M0-P3.1); `i128` rounding helpers `div_round_half_up` (ties away from zero), `div_ceil`, `div_floor`, `round_to_step`, `mul_div_round_half_up`, `mul_div_ceil` returning `None` on division by zero/overflow (M0-P3.2); operation costs `calculate_operation` + `area_milli_m2`/`printed_area_milli_m2`/`perimeter_milli_m`/`length_milli_m`/`operation_units` (`UnitsRule::{PrintedArea,PerPiece,PerimeterM,LengthM,Hours,Fixed}`, `OperationError::{InvalidInput,Overflow}`, min charge, sides; M0-P3.5); pricing pipeline `calculate_price` + `markup`/`effective_margin_bp`/`is_below_margin_floor` (`PricingInput`/`PricingBreakdown` full snapshot, `VolumeTier`/`ClientAdjustment`/`ManualDiscount`, steps 1–7, override, margin floor, `PricingError::{InvalidInput,TierNotApplicable,Overflow}`; M0-P3.6); sheet imposition `calculate_imposition` (`ImpositionInput`/`ImpositionBreakdown`, both orientations max pieces/sheet with not-rotated tie, `n_a`/`n_d`/`per_sheet`, `sheets_base`, waste, setup, `PIECE_TOO_LARGE`/`INVALID_INPUT`/`OVERFLOW`; M0-P3.7); FIFO consumption `consume_fifo` (`StockLot`/`FifoMovement`/`FifoConsumption`, oldest `received_at` then lowest lot id, one movement per lot crossed, lot cost via half-up, remainder reported, `FifoError::{InvalidInput,Overflow}`; M0-P3.8); roll-material calculation `calculate_roll` (printable width, orientation min-L with not-rotated tie-break, `n_across`/`rows`/`L`, waste `L_billed`, `FullWidth`/`ExactArea` policy, cost, `PIECE_TOO_WIDE`/`INVALID_INPUT`/`OVERFLOW`; M0-P3.4); no deps | DB/PDF/i18n/bindings/security tasks (P3.12+) |
| `core/tests/golden_v1.rs` | integration golden-vector test V1 (AC-1): full roll + print + finish + pricing chain, asserts every breakdown field (399 000 → 538 650 → 511 718 → 510 000 c, 2 176 bp) and 1 000 identical runs (M0-P3.9) | — |
| `core/tests/golden_v2_fifo.rs` | integration golden-vector test V2 (AC-5): two-lot FIFO consumption (10 m + 2 m → 480 000 c + 100 000 c = 580 000 c, remainders 0 / 48 000, estimate 600 000 c → variance −20 000 c), input-order independence, 1 000 identical runs (M0-P3.10) | — |
| `core/tests/golden_v3_imposition.rs` | integration golden-vector test V3: SRA3 card imposition (24/sheet both orientations tie → not rotated, 42 base, 44 after 3 % waste, 46 with setup 2), asserts every breakdown field and 1 000 identical runs (M0-P3.11) | — |
| `scripts/check-no-floats.mjs` | no-float scanner for `core/**/*.rs` (`f32`/`f64` tokens + float literals; comments/strings ignored); run by `npm run check:no-floats` and CI (M0-P3.3) | extended with future repository checks |
| `db/src/lib.rs`, `db/src/connection.rs`, `db/src/migrations.rs`, `db/src/backup.rs`, `db/migrations/README.md`, `db/tests/migration_failure.rs` | `sqlite_version()` helper; `open_connection`/`configure_connection` apply and verify `journal_mode=WAL`, `foreign_keys=ON`, `synchronous=FULL` on every connection, with `ConnectionError::{Sqlite,PragmaMismatch}` (M0-P3.12); forward-only runner `run_migrations`/`migrate` with embedded `MIGRATIONS` (empty until M1-P3.1), `schema_migrations` bookkeeping, SHA-256 checksum verification, prefix/out-of-order/unknown-version rejection, single-transaction apply, `MigrationError` codes (M0-P3.13); snapshot/restore helpers `create_snapshot`/`restore_snapshot`/`verify_snapshot` (`Snapshot`, `BackupError::{Sqlite,Connection,Io,InvalidPath,SnapshotMissing,SnapshotInvalid}` + `code()`): online backup copy to temp sibling → `integrity_check` → atomic rename; restore verifies first, restores, re-applies PRAGMAs, re-checks integrity; live-DB path rejected (M0-P3.14); migration-failure restore integration test: snapshot → failing v3 migration → actionable error → restore → reopen on v1 with data intact → fixed v2 applies (M0-P3.15); 19 unit tests + 1 integration test; rusqlite 0.44.0 with bundled SQLite 3.55.0 + sha2 0.11.3 (ADR-008) | repositories (M1-P3.x) |
| `src-tauri/src/{commands,services,models,errors}/` | sample `probe_message` command (`commands/probe.rs`, thin forward to `services/probe.rs` with 3 unit tests); DTOs `models/probe.rs` (`ProbeRequest`/`ProbeResponse`, camelCase); `errors/mod.rs` (`ErrorCode`, `CommandError`, `ErrorHandlingMode::Result` payload); M0-P3.20 | real commands/DTOs/errors per feature; role-specific DTO omission tests (M1+) |
| `src-tauri/src/lib.rs` | Tauri builder + debug log plugin + tauri-specta `invoke_handler` from `bindings::builder()` | setup hooks (migrations, backup) |
| `src-tauri/src/bindings.rs`, `src-tauri/examples/export_bindings.rs`, `src/lib/bindings.ts` | tauri-specta `Builder` (`ErrorHandlingMode::Result`, `collect_commands![probe_message]`); example exports committed `src/lib/bindings.ts`; `npm run bindings:generate` / `bindings:check`; generated file excluded from ESLint (M0-P3.20) | register commands/events in `collect_commands!`/`collect_events!` as features land |
| `src/app/`, `src/components/ui/`, `src/lib/utils.ts` | scaffold + shadcn CLI components (`button`, `table`, `badge`, `input`, `separator`, `tabs`, `direction` — `DirectionProvider` installed via CLI at M0-P3.19); root layout wraps the app in `I18nProvider`; `/` is the minimal FR/AR proof page (M0-P3.19) with the bindings probe card (M0-P3.20) | locked theme/fonts/shell applied at app shell (M2-P4.2), real screens (M2/M3/M4) |
| `src/lib/i18n/` | client provider (`I18nProvider`/`useI18n`), bundled FR/AR catalogs (proof keys only), `localStorage` preference store, `<html lang dir>` + Base UI `DirectionProvider` wiring, tests (M0-P3.19); no i18n library/dependency | full provider/catalogs move or extend in `src/features/i18n/` at M2-P3.15 |
| `src/lib/services/probe.ts`, `src/lib/adapters/probe.ts`, `src/features/bindings-proof/` | probe service contract + `ProbeError`; Tauri adapter (only importer of `@/lib/bindings`, maps ok/error/transport); hook + proof card; adapter tests (3) (M0-P3.20) | full adapter layer + feature folders as features land (M2/M3/M4) |
| Bindings generator / generated TS | installed at M0-P3.20: tauri-specta 2.0.0-rc.30 + specta 2.0.0-rc.29 + specta-typescript 0.0.16 (exact pins), `@tauri-apps/api` 2.13.0; workspace MSRV 1.95 (specta rc.29 requires it; CI uses 1.100.1) | event bindings when needed; upgrade to first stable tauri-specta v2 (exit path ts-rs per ADR-002) |
| PDF engine | Typst 0.15.1 selected by ADR-003 (not installed yet; throwaway spike harness in `spikes/pdf/`) | dependency + templates in `src-tauri/src/services/pdf/` at M2-P3.10 |
| `tests/fixtures/pdf/` | fixed content-only PDF corpus (M0-P3.16): `manifest.json` (corpus v1, format rules, coverage matrix, AC-14 acceptance criteria), `fr_devis.json`, `ar_devis.json`, `bilingual_devis.json` (Arabic client + `Dibond 3mm`, AR above FR, RTL table), `bilingual_bl.json` (deposit/reste à payer), `bidi_stress.json` (18 logical-order probes), `numeric_formats.json` (money/date/qty/percent/amount-in-words/RTL numeric lines), `README.md` | engine spike M0-P3.17; golden-image PDF tests (M2-P3.10+) |
| Schema / migrations | `schema_migrations` bookkeeping only, no domain schema (M0-P3.13) | domain schema M1-P3.1 |

## 7. Decisions in force

- ADR-001: rusqlite 0.44.0 (`bundled`, `backup`) + first-party forward-only migration runner.
- ADR-008: SHA-256 migration checksums use `sha2` 0.11.3 (already in the lockfile via Tauri).
- ADR-002: tauri-specta 2.0.0-rc.30 + specta 2.0.0-rc.29 + specta-typescript 0.0.16 (exact pins) for typed bindings; generated `src/lib/bindings.ts` imports `@tauri-apps/api` 2.13.0; exit path ts-rs + audited wrappers.
- ADR-003: PDF engine is Typst 0.15.1 (`typst`, `typst-layout`, `typst-pdf`, exact pins) behind the `src-tauri/src/services/pdf/` adapter; exit path printpdf 0.14.0 / laminapdf 0.9.0.
- ADR-004: npm is the sole JS package manager (`package-lock.json`).
- ADR-005: shadcn/ui on Base UI (`@base-ui/react`) with `base-nova`/neutral; Radix is the documented exit path.
- ADR-006: Vitest 5.1.2 + jsdom 31.3.0 + React Testing Library 16.3.3; `npm test` = `vitest run`.
- ADR-007: GitHub Actions on `windows-2025` with `frontend` and `rust` verification jobs.
- Design lock: #1 Atelier Clair, locked 2026-12-21 (`docs/dev/design.md`); app theme/fonts applied at M2-P4.2.

## 8. How these boundaries are checked

- `cargo tree -p print-studio-core --depth 1` shows no dependencies; `cargo tree -p print-studio-db --depth 1` shows rusqlite and sha2 only.
- Per-role serialization tests prove cost/margin fields absent for Commercial/Opérateur (M1-P3.28, M4-P5.2).
- No-float check on `core` (AC-2): `npm run check:no-floats` (`scripts/check-no-floats.mjs`) scans `core/**/*.rs` with comments and string/char literals stripped and fails on `f32`/`f64` tokens or float literals; wired into CI (`frontend` job, M0-P3.3).
- PDF corpus review (AC-14): `tests/fixtures/pdf/manifest.json` maps every requirement (shaping, bidi/isolation, RTL tables, mixed-direction runs, numeric formats, bundled fonts) to fixtures/probes; fixtures carry per-check pass criteria; no fixture contains cost/margin fields and display strings follow the manifest format rules. Spike results recorded in `docs/dev/spikes/pdf-arabic.md` (M0-P3.17).
- i18n proof tests (`src/lib/i18n/i18n.test.tsx`, M0-P3.19): restores stored locale, toggles FR/AR with `<html lang dir>` and Base UI `DirectionProvider` without route change, asserts Western digits in both bundled catalogs; runtime smoke on static `out/` verifies RTL and preference persistence across reload.
- Generated-bindings check (M0-P3.20): `src-tauri/src/bindings.rs` + `src-tauri/examples/export_bindings.rs` generate `src/lib/bindings.ts`; `npm run bindings:check` (CI `rust` job: `cargo run -p app --example export_bindings` then `git diff --exit-code -- src/lib/bindings.ts`). Rust service tests cover camelCase response serialization and the tagged error payload; frontend adapter tests cover ok/error/transport mapping; Tauri dev smoke clicked the probe card and observed typed success `{ message: "Dibond 3mm", charCount: 10 }` and error `PROBE_EMPTY_MESSAGE` through the service adapter.
- Tauri capability and CSP audit (M0-P3.21, M4-P3.21).
- CI runs the full check set on every push/PR (ADR-007; see `docs/dev/workflows.md`).
- Review checklist: no SQL outside `db`; no `invoke`/`fetch` outside `src/lib/` adapters; no business rules in commands or components; no `unwrap`/`expect` in production paths; docs updated.
