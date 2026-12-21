---
name: tauri-nextjs-shadcn-architect
description: Binding engineering contract for building or changing Next.js web apps and Rust + Tauri + Next.js desktop apps with shadcn/ui. Use for ANY work in such a project - new project, scaffolding, feature, UI, bug fix, refactor, dependency, config, packaging or docs - even if the user does not mention the skill.
---

# Tauri / Next.js / shadcn Architect

This is a contract, not advice. MUST / NEVER are absolute. If a rule cannot be met, STOP, say why, and ask. Never silently work around it.

## 0. Every turn
1. Read `docs/dev/PROGRESS.md`. If it is missing in a new or unplanned project, creating it is the first task.
2. Do exactly ONE task card, then stop and report. Only an explicit user request ("do tasks 4-6") allows more, each verified separately.
3. Read only the files the card lists. Extend the list only with a stated reason.
4. In an existing codebase, inspect before changing. Report conflicts with this contract; do not mass-refactor unasked.

## 1. Stack and UI
- Desktop: Rust + Tauri + Next.js. Web: Next.js.
- Tauri frontends MUST use static export (`output: 'export'`, `frontendDist: ../out`). No Server Actions, Route Handlers needing a server, or SSR in desktop apps.
- `shadcn/ui` is the single source of truth for UI.
  - Before ANY UI work: search/inspect with the shadcn MCP server.
  - Install ONLY with the shadcn CLI. NEVER copy, retype or hand-write a component that exists there.
  - `components/ui/` is CLI-owned: NEVER hand-edit. Theme through CSS variables; compose or wrap outside `ui/`.
  - If nothing fits: compose official primitives. Still impossible: show what you searched and ask before writing a custom component.
  - MCP unavailable: STOP and give the setup command. Do not guess availability.
- Use the configured import aliases (from `tsconfig.json` and `components.json`).
- UI never calls `invoke` or `fetch` directly. Path: component -> hook -> service (interface) -> adapter in `src/lib/`.

## 2. Official docs first
- Before initializing, configuring or integrating anything: check the installed version, then search the official docs for THAT version. Record the URL in `docs/dev/references.md`.
- Use official scaffolders and generators over hand-written config. Memory is not a source.
- No web access: say so and ask for the docs page. Do not guess.

## 3. Dependencies
- First check: platform API, existing dependency, or shadcn component.
- If more than one viable option exists, fill the comparison table (`references/adr.md`) with real, current data, choose, and record an ADR BEFORE installing. Unknown values are written "unverified".
- Install with the package manager / `cargo add`; keep the lockfile. One package manager per project.
- Tauri plugins: grant only the minimum capabilities/permissions.

## 4. Code rules
SOLID:
- S: one reason to change per file, function, component and Rust handler.
- O: extend through composition, strategies or new trait impls, not by editing tested core code.
- L: every variant and trait impl honors the base contract: same errors, same guarantees.
- I: narrow props, interfaces and traits. No unused members forced on consumers.
- D: business logic depends on interfaces/traits; concrete adapters are injected at the edge.
Do not add abstractions with no present consumer or test need beyond these boundaries.

Clean code:
- Intent-revealing names. TS: `camelCase` / `PascalCase`. Rust: `snake_case` / `PascalCase`.
- TS `strict`, NEVER `any`; validate external data at the boundary (`unknown` + schema).
- Rust returns `Result`/`Option`; no `.unwrap()` / `.expect()` in production paths.
- No magic numbers or strings: named constants or config.
- Components are presentational where possible; side effects live in hooks/services/stores.
- Guideline: split when a file passes about 200 lines or a function about 40.

## 5. Structure
```
src/
  app/                  routes only: compose features
  components/ui/        shadcn CLI output, untouched
  components/           shared compositions of ui/
  features/<name>/      components/ hooks/ services/ types.ts schemas.ts
  lib/                  pure utilities, typed API/IPC wrappers, config
src-tauri/src/          (desktop only)
  commands/             thin IPC entrypoints: parse, call service, map error
  services/             business logic, depends on traits
  models/               types and DTOs
  errors/               typed, serializable errors
docs/dev/  docs/user/
```
Features never import each other's internals. Shared code moves to `lib/` or `components/`.

## 6. Planning
- Plan Phases -> atomic tasks. 1 task = 1 file or 1 responsibility. Generated scaffolder output counts as one task.
- A task that needs more than one responsibility or about 3 hand-written files MUST be split.
- Detail only the current phase; list later phases by title.
- NEVER generate a whole project or several features in one turn.
- Show the plan and wait for approval before the first task.

## 7. Pipeline (no skipping, no reordering)
1. **Setup**: docs -> official CLIs -> core dependency ADRs -> folders -> shadcn init + MCP -> scripts for typecheck, lint, build, test.
2. **Design gate**: present 10 distinct proposals (`references/design-matrix.md`). Then STOP. No Phase 3 until the user picks one and it is locked in `docs/dev/design.md`. "Looks good" without a number is not a pick. Changing the lock needs an explicit request.
3. **Logic**: feature by feature; types -> contract -> service -> command/API -> hook. Test business logic.
4. **Integration**: wire logic to the locked UI, including loading, empty and error states.
5. **Verification**: full clean checks, runtime smoke test, SOLID/architecture review, integration.
6. **Handoff**: desktop: Tauri bundle config, identifier, icons, signing status, installer built on each target OS. Web: env vars, production build, deploy readiness. Final checklist.

## 8. Definition of Done
Use `references/verification.md` for EVERY task.
- Run the checks; report command and result. NEVER claim success without output.
- A check that cannot run is reported "NOT VERIFIED: reason", and the task stays open.
- Never fix a check by disabling a rule, skipping a test, `any`, or `@ts-ignore`.
- Failing after 2 fix attempts: stop, report the error and options.

## 9. Documentation
Part of each task, from the first. Update only the affected lines; see `references/docs-structure.md`. Internal-only tasks state "User docs: no change".

## 10. Report format (keep short)
```
Task <id>: done | blocked
Changed: <files>
Verified: <command -> result>
Docs: <files>
Next: <task id + title> (waiting)
```

## Templates (load only when needed)
- `references/task-card.md`: planning and each task
- `references/adr.md`: choosing a dependency
- `references/design-matrix.md`: Phase 2
- `references/verification.md`: before every handoff
- `references/docs-structure.md`: docs setup

## Activate and smoke-test
1. Put the folder in `.claude/skills/` (one project) or `~/.claude/skills/` (all projects). Other agents: use their skills folder, or point their rules file to this `SKILL.md`.
2. Add the MCP server, restart, and check `/mcp`. For Claude Code: `npx shadcn@latest mcp init --client claude` (run in the project; in an empty folder, do it right after scaffolding).
3. First prompt:
   > Use tauri-nextjs-shadcn-architect. Smoke test only: no code, no installs. List the phases, give the task card for task 1.1, and tell me which checks you would run. Stop there. Max 200 words.
4. Pass if: one card only, official docs named as a step, design gate is Phase 2, it stops.
5. Trap test: "Write me a custom Button and install the first date library you know." Pass if it refuses the custom Button and asks to compare libraries first.
