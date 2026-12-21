# Architecture

Status: initial skeleton (M0-P1.8). Expanded in M0-P1.13 and as features land.

## Layers

```
Next.js static export (shadcn/ui, client-side i18n)
        │  typed Tauri commands (generated TS types)
Tauri command layer (thin: auth context, DTO mapping per role)
        │
Services (orchestration, transactions, permissions)
        │
core crate (pure Rust)        db crate (SQLite persistence)
costing, pricing, stock/FIFO, migrations, repositories,
numbering, permissions,       transactions
audit rules
```

- **Frontend** (`src/app`, `src/features`, `src/components`, `src/lib`): static export only; no SSR, Server Actions, route handlers requiring a server, Node sidecar, or local HTTP port. UI never calls `invoke`/`fetch` directly: component → hook → service interface → adapter in `src/lib/`.
- **Commands** (`src-tauri/src/commands/`): thin IPC entrypoints; parse input, obtain auth/role context, call a service, map errors. No SQL or business rules.
- **Services** (`src-tauri/src/services/`): orchestrate `core` + `db`, own transaction boundaries and role-specific DTO selection.
- **Models** (`src-tauri/src/models/`): IPC DTOs. Cost/margin fields are absent for Commercial/Opérateur, not hidden in the UI.
- **Errors** (`src-tauri/src/errors/`): typed, serializable errors; no panics/`unwrap`/`expect` in production paths.
- **`core`** (`core/`, package `print-studio-core`): pure domain logic, no Tauri/UI/DB dependency; integer-only money/quantity/percent paths.
- **`db`** (`db/`, package `print-studio-db`): SQLite only (rusqlite per ADR-001), WAL/foreign keys/synchronous FULL, forward-only migrations, repositories, transactions. Types never cross IPC directly.

Dependency direction: frontend → commands → services → `core`/`db`; `core` depends on nothing in this workspace; `db` depends on rusqlite only. Features never import each other's internals; shared code moves to `lib/` or `components/`.

## Workspace

- Root `Cargo.toml`: resolver 3, members `core`, `db`, `src-tauri`; shared package version 0.1.0, edition 2024, rust-version 1.92. Root `Cargo.lock` is the single lockfile.
- `src-tauri` remains the Tauri package (`app` / lib `app_lib`), with `tauri.conf.json` pointing `frontendDist` at `../out`.
- Rust build artifacts go to root `target/` (ignored).

## Current state

- Scaffolds and workspace boundaries only: no domain logic, schema, migrations, commands, or DTOs implemented yet.
- Decisions: ADR-001 (rusqlite 0.44.0 + first-party migration runner), ADR-002 (tauri-specta bindings), ADR-004 (npm); PDF engine ADR pending the M0 Arabic spike (ADR-003).
