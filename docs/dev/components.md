# Components (shadcn/ui)

Status: initialized 2026-12-21 (M0-P1.9).

## Source of truth

- `shadcn/ui` is the only UI source; install components **only** through the shadcn CLI/MCP, never copy or hand-write registry components.
- `src/components/ui/` is CLI-owned and must never be hand-edited (not even once). Theme through CSS variables; compose/wrap outside `ui/` (`src/components/`, `src/features/`).
- Config: `components.json` — style `base-nova`, base **Base UI** (ADR-005), `baseColor: neutral`, `cssVariables: true`, `rtl: true`, `iconLibrary: lucide`, `menuColor: default`, `menuAccent: subtle`, `@/*` → `./src/*`.
- Aliases: `@/components`, `@/components/ui`, `@/lib`, `@/lib/utils`, `@/hooks`.
- Theme: `src/app/globals.css` (Tailwind v4, imports `tailwindcss`, `tw-animate-css`, `shadcn/tailwind.css`). The `nova` preset theme is **provisional** until the design gate (M0-P2) locks the visual design; re-theme via presets/CSS variables and the CLI.

## Installed through CLI init (recorded 2026-12-21)

| Path | Origin | Notes |
| --- | --- | --- |
| `src/components/ui/button.tsx` | shadcn registry `button` (Base UI variant) | Emitted by `init`; uses `@base-ui/react/button`, `cn`, `cva`; includes RTL-aware classes |
| `src/lib/utils.ts` | CLI util | Re-exports `cn` from the `cn` package (0.5.2) |

No other shadcn components are installed. `direction` (`DirectionProvider`) is **not** installed; per the RTL guide it must wrap the app when the client-side locale/direction provider is implemented (FR LTR / AR RTL) — add it with the CLI at that task.

## Dependencies added by init

`shadcn` 4.24.1 (runtime dependency for `shadcn/tailwind.css`), `@base-ui/react` 1.10.0, `class-variance-authority` 0.7.1, `cn` 0.5.2, `lucide-react` 1.94.0, `tw-animate-css` 1.5.0. Resolved versions live in `package-lock.json`.

## MCP server

- Configured in `opencode.json` as a local server: `npx shadcn mcp` (resolves the project's installed `shadcn` 4.24.1, so it works offline and cannot drift; official docs show `npx shadcn@latest mcp`).
- Verified 2026-12-21: `opencode mcp list` shows `✔ shadcn connected`; 7 tools are exposed (`get_add_command_for_items`, `get_audit_checklist`, `get_item_examples_from_registries`, `get_project_registries`, `list_items_in_registries`, `search_items_in_registries`, `view_items_in_registries`). `get_project_registries` reported `@shadcn`; `search_items_in_registries` found 33 `button` items.
- Workflow: before any UI work, search/inspect with the MCP tools, then add via CLI (`npx shadcn@latest add <item>`) or the MCP add-command tool. Do not guess availability.

## Follow-ups

- Locale task: add `direction`/`DirectionProvider` and set `lang`/`dir` on `<html>` per French/Arabic locale; keep `--font-sans` defined in `src/app/layout.tsx` (the CLI's `init` updated `globals.css` to `--font-sans: var(--font-sans)` while `layout.tsx` still used `--font-geist-sans`; fixed by renaming the Geist variable to `--font-sans`). Final fonts/theme are chosen at the design gate.
- Resolved in M0-P1.10: `eslint.config.mjs` ignores `target/**`, `src-tauri/target/**`, and `coverage/**`; `npm run typecheck` runs `next typegen && tsc --noEmit`.
