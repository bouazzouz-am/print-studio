# Migrations

Forward-only SQL migrations for the Print Studio database. The runner lives in
`db/src/migrations.rs`; this directory holds the SQL files.

## Conventions

- File name: `NNNN_snake_case.sql` (for example `0001_create_clients.sql`).
  `NNNN` is the `version` (positive integer), the rest is the `name`.
- Versions must be strictly ascending and are never reused. Gaps are allowed.
- One logical change per file. Write plain SQLite DDL/DML; do not include
  transaction control (`BEGIN`, `COMMIT`, `ROLLBACK`) — the runner wraps the
  whole pending set and its `schema_migrations` rows in one transaction.
- `PRAGMA foreign_keys` stays ON during migrations. Table-rebuild migrations
  must follow SQLite's documented procedure instead of toggling the pragma.
- Never edit or delete a migration that may already be applied. Its SHA-256
  checksum is recorded in `schema_migrations`; a mismatch aborts startup. Fix
  forward with a new migration instead.
- Files are embedded at compile time with `include_str!` in the `MIGRATIONS`
  constant, so the packaged app never reads SQL from disk at runtime.

## Current set

- `0001_initial_schema.sql` (version 1, name `initial_schema`) — the complete
  v1 domain schema from PRD §6 (30 tables plus the runner-owned
  `schema_migrations` table). Later schema changes add new migration files;
  never edit this file once applied.
