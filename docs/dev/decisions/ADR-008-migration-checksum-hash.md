# ADR-008: SHA-256 implementation for migration checksums

Date: 2026-12-22  Status: accepted

**Need:** ADR-001 requires a SHA-256 checksum over every embedded migration so the forward-only runner can detect an applied migration whose SQL changed (PRD §5.2; task M0-P3.13). The `db` crate has no hashing dependency yet, so the implementation must be chosen before adding one. Constraints: deterministic lowercase-hex output, pure-Rust Windows x64 build with rustc 1.100.1 / MSRV 1.92, no extra C/asm build friction beyond the bundled SQLite, permissive license, and as little new dependency weight as possible.

| Criterion | A: `sha2` 0.11.3 | B: first-party SHA-256 | C: `ring` 0.17.14 |
|---|---|---|---|
| Version / license (checked 2026-12-22) | 0.11.3 (published 2026-11-30), MIT OR Apache-2.0, rust-version 1.88 | project code, no crate | 0.17.14 (published 2025-03-11), Apache-2.0 AND ISC, rust-version 1.66 |
| Dependency impact | Already resolved in the root `Cargo.lock` at 0.11.3 (Tauri tooling depends on it), so no new package enters the graph; small pure-Rust crate, no build script | No dependency, but ~100+ lines of security-sensitive compression-function code to write, review and maintain forever | Adds a large crypto library with C and assembly backends for one hash; new package in the graph |
| Correctness assurance | RustCrypto-maintained, widely deployed, standard NIST vectors; `Sha256::digest` one-shot API | Must be hand-verified against vectors and re-reviewed on every change; a subtle bug would silently weaken migration detection | Audited, but far more surface than a single hash needs |
| Build / MSRV fit | Pure Rust, edition 2024, rust-version 1.88 ≤ workspace 1.92; no extra toolchain requirements | None | C/asm compilation and a slower release cadence; unnecessary build risk |
| Fit for this project | Best: one direct dependency, already vetted by the existing graph, minimal API | Rejected: avoidable crypto code with no functional gain | Rejected: overkill and heavier build |

**Decision:** Add `sha2 = "0.11.3"` to `db/Cargo.toml` (pinned in the root `Cargo.lock`) and use `sha2::Sha256` through the `Digest` trait to compute a lowercase-hex SHA-256 over the exact UTF-8 bytes of each migration's embedded SQL. The value is stored in `schema_migrations.checksum` and compared byte-for-byte on every startup. The hash stays behind one private `checksum` helper in `db/src/migrations.rs`. Migration identity remains `version`; an applied migration must never be edited — add a new migration instead.

**Rejected:**
- **First-party SHA-256** — no dependency, but security-sensitive code with no maintenance benefit; the RustCrypto crate is already in the lockfile and reviewed upstream.
- **`ring` 0.17.14** — brings a full C/asm crypto stack for a single hash; larger build surface for no benefit.
- **`std::hash::DefaultHasher` / SipHash** — not SHA-256 as required by ADR-001 and not guaranteed stable across Rust releases, so stored checksums could change after a toolchain upgrade.
- **BLAKE3** — different algorithm; would contradict ADR-001 and change the checksum format.

**Consequences / exit path:** Checksums are computed over compile-time-embedded SQL (a few KB), so startup cost is negligible. If the hash implementation is ever replaced, existing `schema_migrations` checksums stay valid only if the replacement emits identical SHA-256 hex; otherwise a compatibility step is required. Keeping the hash behind the private `checksum` function limits any future change to one call site.

**Sources (checked 2026-12-22):**
- crates.io API metadata: https://crates.io/api/v1/crates/sha2 (0.11.3, MIT OR Apache-2.0, rust-version 1.88), https://crates.io/api/v1/crates/ring (0.17.14, Apache-2.0 AND ISC).
- sha2 0.11.3 docs: https://docs.rs/sha2/0.11.3/sha2/ (HTTP 200 — `Sha256::digest` one-shot and incremental APIs).
- RustCrypto hashes repository: https://github.com/RustCrypto/hashes.
- NIST example values (SHA-256 "abc" and empty-string vectors used in unit tests): https://csrc.nist.gov/projects/cryptographic-standards-and-guidelines/example-values (HTTP 200).
- Root `Cargo.lock` (2026-12-22): `sha2` 0.11.3 already resolved transitively via Tauri tooling.
