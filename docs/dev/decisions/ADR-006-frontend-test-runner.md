# ADR-006: Frontend unit test runner

Date: 2026-12-21  Status: accepted

Note: ADR-003 stays reserved for the PDF engine (M0-P3.18). This decision is needed before M0-P1.10 adds the `test` script and test config. E2E runner is out of scope here: PRD §13 already names Playwright for E2E (Tauri) tests; it will be installed with its first E2E task.

**Need:** Pick the unit/component test runner for the Next.js 16.5.3 + React 19.3.1 + TypeScript 5.9.3 + Tailwind 4.3.3 static-export frontend so `npm test` runs non-interactively in CI on Windows and locally. Constraints: Node 26.13.1, ESM/TSX without extra Babel setup, jsdom-based DOM for React components, `@/*` path alias support without duplicating tsconfig, MIT-compatible tooling, alignment with official Next.js guidance. Candidates: Vitest, Jest, built-in `node:test`.

| Criterion | A: Vitest | B: Jest | C: node:test |
|---|---|---|---|
| Version / license (npm, 2026-12-21) | 5.1.2, MIT (Vite 8.4.5 peer) | 30.5.2, MIT | bundled with Node 26.13.1 |
| Transform / ESM+TSX support | Native Vite pipeline; `@vitejs/plugin-react` 6.3.1 handles TSX/React 19; no Babel config | Needs `next/jest`/SWC or ts-jest transformer configuration; CJS-first config adds friction to an ESM TS project | No JSX/TS transform out of the box; needs loader/tsx + custom DOM setup; no component-testing ergonomics |
| DOM / React testing | `jsdom` 31.3.0 environment; React Testing Library 16.3.3 + `@testing-library/jest-dom` 8.0.0 (peer `vitest >=5 <6`) | jsdom + RTL also work | Must wire jsdom/RTL manually |
| Alias/config reuse | Vite 8 native `resolve.tsconfigPaths: true` reads `tsconfig.json` (`@/*` → `./src/*`); one `vitest.config.mts` (the Next guide's `vite-tsconfig-paths` plugin is redundant on Vite 8 and emits a deprecation warning) | Needs `moduleNameMapper` duplicated from tsconfig (or `next/jest`) | Needs custom resolution |
| Official Next.js guidance | Next.js guide `/docs/app/guides/testing/vitest` (updated 2026-11-17) documents this exact stack and warns jsdom 31/Vitest 5 need Node ≥24.15 (satisfied: 26.13.1) | Not the current Next.js guide path | Not covered |
| Watch vs CI | `vitest run` (CI) and `vitest` (watch) from the same config | `jest --ci` | `node --test` only |
| Fit for this project | Best: official Next.js path, least config, fast TSX/React tests, works on installed Node/toolchain | Viable but heavier transform config and CJS friction with Next 16 | Insufficient for React component tests; fine for plain Node scripts only |

**Decision:** Use **Vitest 5.1.2** with `jsdom` 31.3.0, React Testing Library 16.3.3, `@testing-library/dom` 10.4.2, `@testing-library/jest-dom` 8.0.0, `@vitejs/plugin-react` 6.3.1, and `@types/node` 24.19.5 (Vitest 5 peer requires `@types/node` ≥22/24; replaces scaffold `@types/node` 20). Install with npm (ADR-004). Config in `vitest.config.mts` (react plugin, `resolve.tsconfigPaths: true` — native Vite 8 alias resolution; `vite-tsconfig-paths` from the Next guide was removed because Vite 8 deprecated it in favour of the built-in option; `environment: "jsdom"`; setup `src/test/setup.ts` importing `@testing-library/jest-dom/vitest`). Scripts: `test` = `vitest run` (non-interactive for CI/verification), `test:watch` = `vitest`. Resolved versions are pinned in `package-lock.json`.

**Rejected:**
- **Jest** — mature and widely used, but requires extra transform/mapper configuration for a Next 16 ESM TS project and is not the current official Next.js testing guide path.
- **node:test** — zero dependency, but cannot render TSX/React components without assembling a transform and DOM stack by hand; kept only as a hypothetical for plain Node scripts, not used.
- **Playwright / browser-mode Vitest** — real browsers solve E2E, which is a separate PRD §13 concern (Playwright installer card); unit tests stay in jsdom for speed.

**Consequences / exit path:** Test files use explicit imports from `vitest` (`describe`, `it`, `expect`; no globals) and live as `*.test.ts(x)` under `src/`. `tsc --noEmit` covers tests and config; `vitest run` must exit 0 in the pre-handoff checklist. If Vitest blocks on a Next-specific feature (e.g. async Server Components are unsupported by Vitest per the guide), cover that flow with the Playwright E2E suite rather than changing the unit runner. Switching to Jest later only requires replacing the config, setup import, and test imports.

**Sources (checked 2026-12-21):**
- Next.js Vitest guide: https://nextjs.org/docs/app/guides/testing/vitest (HTTP 200; updated 2026-11-17; Node ≥24.15 for Vitest 5/jsdom 31; install list; `vitest.config.mts`).
- Vitest Getting Started: https://vitest.dev/guide/ (HTTP 200); Configuring Vitest: https://vitest.dev/config/ (HTTP 200).
- React Testing Library: https://testing-library.com/docs/react-testing-library/intro/ (HTTP 200); jest-dom: https://github.com/testing-library/jest-dom (HTTP 200).
- npm registry metadata (checked 2026-12-21): `vitest` 5.1.2 (engines `^22.12.0 || ^24.0.0 || >=26.0.0`), `@vitejs/plugin-react` 6.3.1 (peer `vite ^8.0.0`), `vite` 8.4.5 (bundled `resolve.tsconfigPaths` option in `node_modules/vite/dist/node/index.d.ts`), `jsdom` 31.3.0 (engines `^22.22.2 || ^24.15.0 || >=26.0.0`), `@testing-library/react` 16.3.3, `@testing-library/dom` 10.4.2, `@testing-library/jest-dom` 8.0.0 (peer `vitest >=5 <6`), `@types/node` 24.19.5, `jest` 30.5.2, `vite-tsconfig-paths` 6.1.1 (installed then removed: Vite 8 warns the plugin is superseded by `resolve.tsconfigPaths`).
