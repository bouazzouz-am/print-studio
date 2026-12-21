# AGENTS.md

## Repo state
- Frontend scaffolded with official `create-next-app@16.5.3` (App Router, `src/`, TypeScript, Tailwind 4, ESLint, npm/`package-lock.json`; import alias `@/*`); Tauri shell scaffolded in `src-tauri/` with `@tauri-apps/cli` 2.13.1 (`tauri` 2.13.1, Cargo package `app`/lib `app_lib`, `frontendDist: "../out"`, `devUrl: http://localhost:3000`, window "Print Studio"; identifier still default `com.tauri.dev`). Design decisions in `docs/dev/decisions/` (ADR-001, ADR-002, ADR-004; ADR-003 reserved for PDF engine). Rust workspace (`core`/`db`) not yet created. Verified commands: `npm ci`, `npm run build`, `npm run dev`, `npm run tauri dev`; do not invent other script names — see `docs/dev/workflows.md` and update it as scripts are established (M0-P1.10/M0-P1.11).
- `docs/dev/PROGRESS.md` is the execution tracker (current/next task, milestone tables); update it plus the task card on every handoff. Next.js 16.5.3 `next dev` appends its agent-rules block to this `AGENTS.md` automatically — preserve existing repo sections.

## Binding contracts
- `.agents/skills/tauri-nextjs-shadcn-architect/SKILL.md` is a MUST/NEVER engineering contract for all work, not optional advice. Its gates: read/update `docs/dev/PROGRESS.md` every turn; one task card per turn unless the user names more; plan approval before first task; 10-proposal design gate locked in `docs/dev/design.md` before implementation; ADR in `docs/dev/decisions/` before any non-trivial dependency; official docs URL+version in `docs/dev/references.md`; verification checklist in `references/verification.md` for every task.
- `docs/PRD.md` (v1.0, locked) is the normative spec. §7 calculation rules and §7.9 vectors win over prose summaries. Do not build §1.2 non-goals or reopen §17.2 resolved decisions.

## Non-negotiables an agent would likely miss
- **Integers only in `core`**: money `i64` centimes, percents `i32` bp, dims `i64` mm, qty `i64` milli-units, unit cost `i64` milli-centimes per base unit; intermediate math in `i128`; half-up rounding; no `f32`/`f64` in money/qty/percent paths (lint-enforced, AC-2). Every line persists full inputs/intermediates in `breakdown` JSON.
- **Markup vs margin**: step-2 applies markup on cost; margin floor uses margin on price. UI must label them distinctly at all times ("Majoration sur coût" / "Marge sur prix" + Arabic). Below-floor price requires Gérant approval with reason, audited; Commercial can only request it.
- **Authz is in Rust**: role-specific DTOs omit cost/margin fields for Commercial/Opérateur (absent from serialized payload, not UI-hidden); prove with serialization tests. Never trust UI gating.
- **Data integrity**: SQLite WAL, `foreign_keys=ON`, `synchronous=FULL`; each state-changing op in one transaction. Forward-only migrations run at startup after automatic backup, auto-restore on failure. Quote revisions immutable once status ≥ `envoye` (edits fork new revision). Issued documents/PDFs write-once. Document numbers gap-free, assigned at issue inside the same transaction, protected by a high-water-mark sidecar across restores.
- **Stock**: FIFO by lot `received_at` (tie: lot id), one movement per lot crossed; negative-stock lot at last purchase cost when short, next purchase reconciles it first. Stock is deducted at job start (`a_faire → en_production`), reconciled by actual/waste deltas. `track_stock=false` still costs into estimates. Cancelled job reverses estimated movements but keeps logged actual/waste.
- **Desktop/frontend constraints**: Next.js static export (`output: 'export'`, `frontendDist: ../out`), no SSR/Server Actions/route handlers, no Node sidecar, no local HTTP port. Tauri commands are thin over services; typed TS bindings generated from Rust. UI never calls `invoke`/`fetch` directly: component → hook → service interface → adapter in `src/lib/`. shadcn/ui via CLI/MCP only; never hand-edit `components/ui/`.
- **i18n/locale**: per-user FR/AR (RTL) via client-side provider with no locale route prefixes; bundled catalogs. Western digits `0–9`, `DD/MM/YYYY`, `12 500 DA` (decimals only when non-zero). Arabic-normalized search; bidi isolation for mixed text.
- **PDF**: library is deliberately unchosen until the M0 Arabic spike passes AC-14 (bundled fonts, shaping, bidi, RTL tables); don't pick one ad hoc. Documents never show cost/margin. Optional HT/TVA/TTC block is off by default and informational only; no invoicing/timbre/G50.
- **Tax/price mode**: price entry can be HT or TTC per agency settings; `show_tva_info` defaults false; starter catalog items are flagged "à vérifier" and block sending (configurable) until confirmed.

## Testing anchors (PRD §7.9, §13, §15)
- Golden vectors V1 (`P_final = 510 000 c`), V2 (FIFO), V3 (imposition 46 sheets) are mandatory regression tests; add property tests (monotonicity, idempotent recalc, rounding invariants, `Σ movements = remaining`).
- Also required: migration-from-every-prior-schema fixture tests, per-role serialization tests, PDF golden images (FR/AR/bilingual on Windows CI), crash/soak kill-during-write on DB layer, E2E wizard → devis → job → delivery → payment.
- Every task updates only affected lines of `docs/dev/` and `docs/user/`; internal-only tasks state "User docs: no change".

<!-- BEGIN:nextjs-agent-rules -->

## This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may all differ from your training data. Read the relevant guide in `node_modules/next/dist/docs/` (resolved from this file's directory; in monorepos the `next` package may not be visible from the repo root) before writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at `node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a diff only re-creates the uncommitted change; committing it with your work keeps the tree clean.

<!-- END:nextjs-agent-rules -->

<!-- BEGIN:nextjs-agent-upgrade -->

## Next.js upgrade reminders

Upgrade reminders emitted by this project's installed Next.js CLI during `next dev` or `next build` are part of the `experimental.agentUpgrade` workflow. Follow these reminders' instructions while respecting user instructions declining upgrades.

<!-- END:nextjs-agent-upgrade -->
