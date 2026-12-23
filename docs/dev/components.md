# Components (shadcn/ui)

Status: initialized 2026-12-21 (M0-P1.9).

## Source of truth

- `shadcn/ui` is the only UI source; install components **only** through the shadcn CLI/MCP, never copy or hand-write registry components.
- `src/components/ui/` is CLI-owned and must never be hand-edited (not even once). Theme through CSS variables; compose/wrap outside `ui/` (`src/components/`, `src/features/`).
- Config: `components.json` — style `base-nova`, base **Base UI** (ADR-005), `baseColor: neutral`, `cssVariables: true`, `rtl: true`, `iconLibrary: lucide`, `menuColor: default`, `menuAccent: subtle`, `@/*` → `./src/*`.
- Aliases: `@/components`, `@/components/ui`, `@/lib`, `@/lib/utils`, `@/hooks`.
- Theme: `src/app/globals.css` (Tailwind v4, imports `tailwindcss`, `tw-animate-css`, `shadcn/tailwind.css`). The `nova` preset theme is **provisional**: design **#1 Atelier Clair** is locked in `docs/dev/design.md` (M0-P2.2); its tokens replace the `nova` values in `globals.css` and the bundled IBM Plex fonts replace Geist at M2-P4.2 (app shell). Re-theme via CSS variables and the CLI only.

## Installed through CLI init (recorded 2026-12-21)

| Path | Origin | Notes |
| --- | --- | --- |
| `src/components/ui/button.tsx` | shadcn registry `button` (Base UI variant) | Emitted by `init`; uses `@base-ui/react/button`, `cn`, `cva`; includes RTL-aware classes |
| `src/lib/utils.ts` | CLI util | Re-exports `cn` from the `cn` package (0.5.2) |
| `src/components/ui/table.tsx` | shadcn registry `table` (Base UI variant) | Added via CLI at M0-P2.1a (`npx shadcn add @shadcn/table`) |
| `src/components/ui/badge.tsx` | shadcn registry `badge` (Base UI variant) | Added via CLI at M0-P2.1a (`@shadcn/badge`) |
| `src/components/ui/input.tsx` | shadcn registry `input` (Base UI variant) | Added via CLI at M0-P2.1a (`@shadcn/input`) |
| `src/components/ui/separator.tsx` | shadcn registry `separator` (Base UI variant) | Added via CLI at M0-P2.1a (`@shadcn/separator`) |
| `src/components/ui/tabs.tsx` | shadcn registry `tabs` (Base UI variant) | Added via CLI at M0-P2.1b (`@shadcn/tabs`) |
| `src/components/ui/direction.tsx` | shadcn registry `direction` (Base UI variant) | Added via CLI at M0-P3.19 (`npx shadcn@latest add @shadcn/direction`); re-exports `DirectionProvider`/`useDirection` from `@base-ui/react/direction-provider`; wrapped by `I18nProvider` in `src/lib/i18n/provider.tsx` (FR LTR / AR RTL) |

### Design previews (removed at M0-P2.2)

Design previews were temporary Phase 2 mocks at `src/app/preview/**` and `src/features/design-preview/**` (proposals #1 and #3); they used the CLI-owned `button`/`table`/`badge`/`input`/`separator`/`tabs` primitives and preview-scoped CSS variables. All preview code was removed when the design was locked (M0-P2.2); the CLI-owned components listed above remain installed for the app.

## Dependencies added by init

`shadcn` 4.24.1 (runtime dependency for `shadcn/tailwind.css`), `@base-ui/react` 1.10.0, `class-variance-authority` 0.7.1, `cn` 0.5.2, `lucide-react` 1.94.0, `tw-animate-css` 1.5.0. Resolved versions live in `package-lock.json`.

## MCP server

- Configured in `opencode.json` as a local server: `npx shadcn mcp` (resolves the project's installed `shadcn` 4.24.1, so it works offline and cannot drift; official docs show `npx shadcn@latest mcp`).
- Verified 2026-12-21: `opencode mcp list` shows `✔ shadcn connected`; 7 tools are exposed (`get_add_command_for_items`, `get_audit_checklist`, `get_item_examples_from_registries`, `get_project_registries`, `list_items_in_registries`, `search_items_in_registries`, `view_items_in_registries`). `get_project_registries` reported `@shadcn`; `search_items_in_registries` found 33 `button` items.
- Workflow: before any UI work, search/inspect with the MCP tools, then add via CLI (`npx shadcn@latest add <item>`) or the MCP add-command tool. Do not guess availability.

## Follow-ups

- Final fonts/theme: locked design #1 Atelier Clair (`docs/dev/design.md`) — IBM Plex Sans + IBM Plex Sans Arabic loaded with `next/font/local` from bundled WOFF2 (replacing Geist), and locked tokens applied to `globals.css`, both at M2-P4.2. Note: `shadcn init` rewrote `globals.css` to `--font-sans: var(--font-sans)`; keep `--font-sans` defined in `src/app/layout.tsx`.
- Locale task done at M0-P3.19: `direction` installed via CLI and wired with `<html lang dir>` through `I18nProvider` (proof page; full provider/catalogs at M2-P3.15).
- Resolved in M0-P1.10: `eslint.config.mjs` ignores `target/**`, `src-tauri/target/**`, and `coverage/**`; `npm run typecheck` runs `next typegen && tsc --noEmit`.
