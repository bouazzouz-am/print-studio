# ADR-004: Frontend package manager

Date: 2026-12-21  Status: accepted

Note: ADR-003 is reserved by the M0 task plan for the PDF engine choice (M0-P3.18); this tooling decision takes the next free number. The task card M0-P1.5 requires a single package manager and starter lockfile; `references.md` flagged that the choice had to be made before scaffolding.

**Need:** Choose one JavaScript package manager for the Next.js frontend and Tauri CLI workflow so the project keeps exactly one lockfile. Constraints: Windows 10+ desktop dev, Next.js 16.5.3 official scaffolder (`create-next-app`), Tauri 2.13.x CLI integration, stable offline/CI installs (`npm ci`), minimal extra tooling. Candidates must already be installed or bundled: npm 11.20.0 (bundled with Node 26.13.1), pnpm 12.23.0, bun 1.4.5.

| Criterion | A: npm | B: pnpm | C: Bun |
|---|---|---|---|
| Version / last release | Installed 11.20.0; registry latest 12.2.3 (Artistic-2.0, engines Node ^22.22.2 / ^24.15.0 / >=26.0.0) | Installed 12.23.0; registry latest 12.30.1 (MIT, engines Node >=18) | Installed 1.4.5; registry latest 1.5.0 (MIT) |
| Maintenance activity | Ships with every Node.js release; maintained by npm, Inc./GitHub; largest ecosystem compatibility | Very active, widely used; independent release cadence | Very active; bundles its own runtime, package manager, test runner, and bundler |
| Tauri / Next.js / Rust fit (static export?) | First-class: `create-next-app --use-npm` supported explicitly, default lockfile `package-lock.json`; `npm run`/`npm exec` standard for Tauri CLI (`npm run tauri`); no symlinked store, so Windows and Tauri bundling see a plain `node_modules`. | Supported by create-next-app (`--use-pnpm`); content-addressed store + symlinked `node_modules` works but adds a store location dependency that can complicate Windows CI/caching and Tauri bundling; `pnpm-lock.yaml`. | Supported by create-next-app (`--use-bun`); adds a second JS runtime/toolchain beyond Node, not needed for Next.js + Tauri; `bun.lock`. |
| Bundle / binary / runtime cost | Dev/build tool only; not shipped in the Tauri installer; already present with Node, zero extra install. | Dev/build tool only; requires global/corepack install and store; not shipped. | Dev/build tool only; requires separate Bun install; not shipped. |
| API ergonomics and typing | `npm ci` reproducible installs from `package-lock.json`; `npm run` scripts work identically in PowerShell/CI; no extra config. | Fast installs; workspace features unused for a single frontend package. | Fast installs; extra runtime surface unnecessary here. |
| License | Artistic-2.0 | MIT | MIT |
| Project fit | Best fit: zero new tooling, official scaffolder default path, deterministic lockfile, lowest Windows/Tauri friction. | Viable alternative if monorepo/workspace needs appear; not needed for v1. | Not justified for v1; would add a runtime/toolchain the app does not use. |

**Decision:** Use **npm** (installed 11.20.0) as the sole package manager for this repository, with `package-lock.json` committed and `npm ci` used for clean installs. Next.js scaffolding was run with `create-next-app@16.5.3 --use-npm`. No `pnpm-lock.yaml` or `bun.lock` will be created.

**Rejected:**
- **pnpm** — supported and fast, but adds an external store/symlink layout with no workspace need in v1; npm is already bundled with Node.
- **bun** — would introduce an additional runtime/toolchain; `create-next-app` and Next.js run on Node here anyway.
- **yarn** — not installed on the machine (`(not installed)` in `references.md`); no reason to add it.

**Consequences / exit path:** All JS commands are documented as `npm run <script>` (e.g. `npm run build`, `npm run dev`, `npm run lint`). CI uses `npm ci`. Dependency installation must not mix managers; check for stray lockfiles in reviews. Switching to pnpm later is possible by deleting `package-lock.json`/`node_modules`, running `pnpm import`, and updating scripts/CI docs — no application code changes required.

**Sources (checked 2026-12-21):**
- Local CLI versions: `npm --version` 11.20.0, `pnpm --version` 12.23.0, `bun --version` 1.4.5 (recorded in `docs/dev/references.md`).
- npm registry metadata: https://registry.npmjs.org/npm/latest (12.2.3, Artistic-2.0), https://registry.npmjs.org/pnpm/latest (12.30.1, MIT), https://registry.npmjs.org/bun/latest (1.5.0, MIT).
- Next.js CLI docs: https://nextjs.org/docs/app/api-reference/cli/create-next-app (HTTP 200; documents `--use-npm`, `--use-pnpm`, `--use-yarn`, `--use-bun`).
- `npx create-next-app@16.5.3 --help` output (2026-12-21) confirmed `--use-npm` and `--disable-git`.
- Tool docs already in `references.md`: https://docs.npmjs.com/, https://pnpm.io/, https://bun.com/docs.
