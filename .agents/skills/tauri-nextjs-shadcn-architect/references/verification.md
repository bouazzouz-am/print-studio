# Pre-Handoff Verification
Use the project's own scripts. Mark pass / fail / n/a (with reason).

## Checks
- [ ] Typecheck (e.g. `tsc --noEmit`)
- [ ] Lint (ESLint or the configured tool; `next lint` no longer exists in Next.js 16)
- [ ] Tests for changed logic
- [ ] Frontend build (`next build`)
- [ ] Rust: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`
- [ ] Runtime: run the changed flow, no console/terminal errors (`tauri dev` for desktop)
- [ ] Phase end / release: `tauri build` or production start

Docs-only tasks: check links and commands instead of building.

## SOLID and architecture
- [ ] S: one responsibility per changed unit
- [ ] O: extended without rewriting tested core
- [ ] L: implementations honor the contract
- [ ] I: no unused props or trait methods
- [ ] D: no `invoke`/`fetch`/fs inside UI or business logic
- [ ] No `any`, `@ts-ignore`, production `unwrap`/`expect`, magic values
- [ ] `components/ui/` not hand-edited
- [ ] New dependency has an ADR
- [ ] Docs and PROGRESS.md updated

## Evidence
| Command | Result |
|---|---|
| | |
