# Workflows — Setup, Run, Test, Build

Only commands actually verified on this machine are listed as verified. Add commands here as their tasks complete; do not invent script names.

Environment at verification time (2026-12-21): Windows 11 Home 10.0.26300 x64, Node v26.13.1, npm 11.20.0, Rust 1.100.1 `stable-x86_64-pc-windows-msvc`, WebView2 Runtime 159.0.4402.72, Visual Studio 18 Community (MSVC linker), package manager npm (ADR-004).

## Setup

```powershell
npm ci
```

Installs frontend and Tauri CLI dependencies from `package-lock.json`. Verified 2026-12-21 (349 packages + `@tauri-apps/cli` 2.13.1 added later; 0 vulnerabilities).

## Development

### Web frontend only

```powershell
npm run dev
```

Next.js 16.5.3 dev server (Turbopack) at `http://localhost:3000`. Verified 2026-12-21: HTTP 200, default page title "Create Next App". Stop with `Ctrl+C`.

### Desktop app (Tauri dev)

```powershell
npm run tauri dev
```

- Tauri CLI 2.13.1 runs `beforeDevCommand` (`npm run dev`) and loads `devUrl` `http://localhost:3000`.
- Rust scaffold (`src-tauri/`) builds to `src-tauri/target/debug/app.exe` and opens the window titled **Print Studio**.
- First cold compile verified 2026-12-21: 345 crates, `Finished dev profile ... in 3m 24s`; window opened and Next served `GET / 200`.
- In `src-tauri/tauri.conf.json`: `build.frontendDist = "../out"`, `devUrl = "http://localhost:3000"`, `beforeDevCommand = "npm run dev"`, `beforeBuildCommand = "npm run build"`.
- To stop, close the window and press `Ctrl+C` in the terminal; if needed terminate the `cmd`/`cargo`/`app`/`node` process tree and free port 3000.

## Build

```powershell
npm run build
```

Next.js production build. Verified 2026-12-21: compiled with Turbopack, TypeScript checked, 4/4 static pages generated (`/` and `/_not-found`). Note: `output: 'export'` (writing to `out/` for Tauri `frontendDist`) is not configured yet — pending M0-P1.7.

Tauri release build / installer: not run yet (pending static export and bundle configuration).

## Tests and Lint

| Command | Status |
| --- | --- |
| `npm run lint` | Script exists from scaffold (ESLint 10.17.0); not yet verified — M0-P1.10 configures/verifies frontend checks. |
| Typecheck | Covered temporarily by `npm run build` (Next runs TypeScript); dedicated script pending M0-P1.10. |
| Rust workspace (`cargo check` / `fmt` / `clippy` / `test`) | Pending Rust workspace creation and M0-P1.11. |

## Scaffold Notes

- Frontend: `create-next-app@16.5.3` (`--ts --app --src-dir --tailwind --eslint --import-alias "@/*" --use-npm --disable-git --no-agents-md --no-agent-feedback`); import alias `@/*`; Tailwind v4 via `@tailwindcss/turbopack`.
- Root `AGENTS.md` conflict-check: `create-next-app .` refuses root containing `.agents/` and `AGENTS.md`, so scaffold was generated in a temp directory and copied in (same generated output).
- Next.js 16.5.3 `next dev` appends `<!-- BEGIN:nextjs-agent-rules -->` / upgrade reminders blocks to root `AGENTS.md` on each run (existing sections preserved).
- Tauri: `npx tauri init --ci --app-name print-studio --window-title "Print Studio" --frontend-dist "../out" --dev-url http://localhost:3000 --before-dev-command "npm run dev" --before-build-command "npm run build"` generated `src-tauri/` (Cargo package `app` / lib `app_lib`, edition 2024, rust-version 1.92, `tauri` 2.13.1, `tauri-build` 2.8.1, `tauri-plugin-log` 2.10.2). Bundle identifier is still the scaffold default `com.tauri.dev`; product identity/branding (Q2) is deferred to M5/v1.0.
