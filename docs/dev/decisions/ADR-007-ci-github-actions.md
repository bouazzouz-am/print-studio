# ADR-007: CI on GitHub Actions (Windows) for the verification pipeline

Date: 2026-12-21  Status: accepted

Note: needed before M0-P1.12 adds `.github/workflows/ci.yml`. Scope is verification only: no release signing, packaging or deployment (those stay out of scope per the M0-P1.12 card). ADR-003 stays reserved for the PDF engine (M0-P3.18).

**Need:** Run the already-established local checks on the real target platform for every push to `main` and every pull request, without adding runtime dependencies or secrets: frontend `npm run typecheck`, `npm run lint`, `npm test`, `npm run build`; Rust `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`. The repository lives on GitHub (`bouazzouz-am/print-studio`, default branch `main`), so the provider is fixed; the open choices are runner image, job layout, toolchain pinning and which external actions to trust.

Platform detail checked before choosing the layout: `tauri::generate_context!()` embeds `frontendDist` assets only outside dev builds — tauri-codegen 2.8.1 `src/context.rs:178` skips the directory when `dev && config.build.dev_url.is_some()`. Verified locally: with `out/` removed and `cargo clean -p app`, both `cargo clippy -p app` and `cargo test -p app` exit 0. So debug-profile clippy/test do **not** need the static export; only release/`tauri build` runs do.

| Criterion | A: split `frontend` + `rust` jobs | B: one job (build, then Rust) | C: split jobs + `out/` artifact handoff |
|---|---|---|---|
| Runner | 2 × `windows-2025` (4 CPU/16 GB public, 2 CPU/8 GB private) | 1 × `windows-2025` | 2 × `windows-2025` |
| Artifact plumbing | none (debug Rust checks need no `out/`) | none | `upload-artifact` + `download-artifact` |
| Wall clock on a 2-CPU private runner | ~max(frontend ≈4 min, Rust ≈8 min) | ≈12 min serial | ≈8 min + transfer |
| Failure attribution | separate job status per area | mixed steps in one run | separate |
| External code executed | `actions/checkout@v7`, `actions/setup-node@v7` (GitHub-owned) | same | + 2 GitHub-owned artifact actions |
| Toolchain pinning | Node `26.13.1` via `setup-node`; Rust `1.100.1` + rustfmt/clippy via `rustup` | same | same |
| Project fit at M0 | best: parallel, no coupling, no artifacts | simplest to read, but serial and couples unrelated checks | premature: artifact wiring for no present need |

**Decision:** Use GitHub Actions with two independent jobs on `windows-2025`:
- `frontend`: `actions/checkout@v7` → `actions/setup-node@v7` (`node-version: "26.13.1"`, `cache: npm`) → `npm ci` → `npm run typecheck` → `npm run lint` → `npm test` → `npm run build`.
- `rust`: `actions/checkout@v7` → `rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy` + `rustup default 1.100.1` → `cargo fmt --check` → `cargo clippy -- -D warnings` → `cargo test`.

Both jobs run the documented commands verbatim, need only `contents: read`, and share no files.

**Rejected:**
- **One job (build then Rust)** — no artifact plumbing either, but runs ~12 min serially on a 2-CPU runner and reports unrelated failures in one status. Revisit if parallel runners become unavailable.
- **Split jobs with `out/` artifact handoff** — needed only once a job runs release-profile checks or `tauri build`; at M0 it adds upload/download steps for a directory the Rust job does not read.
- **Third-party Rust actions (`dtolnay/rust-toolchain`, `Swatinem/rust-cache`)** — convenient and widely used, but each is external code running in the build; the image already ships Rust 1.100.1/rustfmt, and `rustup` pins clippy with one transparent command. Introduce only with a new ADR if cold-build time hurts.
- **Ubuntu runner** — cheaper and faster, but the product ships Windows MSVC binaries; Linux would not catch MSVC, WebView2 or `rusqlite` `bundled` build issues, which are exactly the platform risks here.
- **No CI (local checks only)** — the M0-P1.12 card requires automated checks; local-only verification cannot gate pushes or pull requests.

**Consequences / exit path:** Action majors are pinned (`@v7`) and toolchains by exact version; resolved action releases (checkout v7.0.1, setup-node v7.2.0) and runner-image contents are recorded in `docs/dev/references.md`, and `docs/dev/workflows.md` documents the pipeline plus its local equivalent. The workflow needs no secrets. Adding caching, release-profile Rust checks, extra OSes or packaging requires a new ADR; if the pipeline is rejected upstream, the identical command list runs locally unchanged.

**Sources (checked 2026-12-21):**
- GitHub-hosted runners reference (labels, hardware, `windows-2025`): https://docs.github.com/en/actions/reference/runners/github-hosted-runners (HTTP 200)
- Workflow syntax (`on`, `permissions`, `concurrency`, `timeout-minutes`, `run`): https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax (HTTP 200)
- Triggering a workflow (`push`, `pull_request`, `workflow_dispatch`): https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow (HTTP 200)
- `actions/checkout` README (v7): https://github.com/actions/checkout (HTTP 200; latest release v7.0.1, 2026-07-20 via GitHub API)
- `actions/setup-node` README (v7; `node-version`, `cache: npm`): https://github.com/actions/setup-node (HTTP 200; latest release v7.2.0, 2026-12-02 via GitHub API)
- Windows Server 2025 runner image (preinstalled Rust 1.100.1, rustfmt 1.11.0, rustup 1.29.3, Node 22.24.0; image 20261213.340.1): https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-VS2026-Readme.md (HTTP 200)
- Node.js 26.13.1 Windows x64 distribution available to `setup-node`: https://nodejs.org/dist/v26.13.1/SHASUMS256.txt (HTTP 200)
- Local evidence: tauri-codegen 2.8.1 `src/context.rs:178` (dev builds with `devUrl` skip asset embedding) and `src/context.rs:187-190` (release builds panic when `frontendDist` is missing).
