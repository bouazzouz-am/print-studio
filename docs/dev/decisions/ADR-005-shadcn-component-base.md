# ADR-005: shadcn/ui component base

Date: 2026-12-21  Status: accepted

Note: ADR-003 remains reserved for the PDF engine choice (M0-P3.18). This decision is required before `shadcn init` (M0-P1.9): shadcn 4.24.1 makes the underlying primitive library an explicit choice (`--base base|radix|aria`), and every generated component depends on it.

**Need:** Pick the primitive library behind shadcn/ui before initializing the component system. Constraints: PRD mandates shadcn/ui as the only UI source; French/Arabic UI with RTL; offline desktop app (no runtime CDN); Next.js 16.5.3 + React 19.3.1 + Tailwind 4.3.3; long-lived maintenance; CLI-only component installation (no hand-written `components/ui/`). Candidates exposed by `npx shadcn@4.24.1 init --base`: `base` (Base UI), `radix` (Radix UI), `aria` (React Aria).

| Criterion | A: base (Base UI) | B: radix (Radix UI) | C: aria (React Aria) |
|---|---|---|---|
| Package / version (npm, checked 2026-12-21) | `@base-ui/react` 1.10.0 | `radix-ui` 1.9.1 (unified package) | `react-aria-components` 1.23.0 |
| License | MIT | MIT | Apache-2.0 |
| shadcn status | Default target of shadcn 4.x; `init` default preset (`nova`) and current docs (`/docs/components/base/*`) | Fully supported; separate docs (`/docs/components/radix/*`); classic components and largest existing ecosystem | Supported; separate docs (`/docs/components/aria/*`); strongest accessibility/i18n heritage |
| RTL / Arabic | Supported; `init --rtl` transforms components to logical properties and `rtl:` variants | Supported; same `--rtl` pipeline | Supported; React Aria has first-class locale/direction handling |
| Component coverage in shadcn registry | Full current catalogue (same names as docs index) | Full catalogue (mature, unchanged APIs) | Full catalogue |
| Maintenance / maturity | Base UI reached v1 (stable API); maintained by the MUI team; newest of the three | Oldest and most widely deployed; stable, large third-party ecosystem | Mature, Adobe-maintained; different composition model, fewer shadcn examples |
| Fit for this project | Best: official default path, one dependency, current docs and presets, RTL pipeline, smallest deviation from the documented CLI workflow | Viable fallback: most battle-tested, but now the non-default path in shadcn docs/presets | Not justified: Apache-2.0 is fine, but its API model and shadcn coverage add risk without a requirement it uniquely meets |

**Decision:** Initialize shadcn/ui with **`--base base`** (Base UI 1.10.0), using the CLI default preset (`nova`), CSS variables, `--rtl` (Arabic RTL requirement), and `--pointer`. The preset theme is provisional: the design gate (M0-P2) locks the visual design and may re-apply a preset/theme via the CLI.

**Rejected:**
- **radix** — mature and fully supported, but shadcn 4.x moved its default path, docs and presets to `base`; choosing radix would mean maintaining a non-default configuration for no functional gain. Kept as the documented exit path.
- **aria** — strongest low-level accessibility story, but the composition model differs from the shadcn examples and presets, and no PRD requirement needs it.

**Consequences / exit path:** `components.json` records `"base": "base"` (or the CLI equivalent) and `"rtl": true`; `components/ui/` is CLI-owned and regenerable. `init` adds the `shadcn` runtime package for shared Tailwind v4 utilities (`@import "shadcn/tailwind.css"`), plus Base UI and icon dependencies. If Base UI blocks a required component, has an RTL defect, or loses maintenance, re-initialize with `--base radix` (or `aria`) and re-add components through the CLI; only `components/ui/` and dependency entries change because compositions stay outside `ui/`.

**Sources (checked 2026-12-21):**
- shadcn/ui Next.js installation: https://ui.shadcn.com/docs/installation/next (HTTP 200).
- shadcn/ui CLI (init flags `--base`, `--preset`, `--rtl`, `--pointer`): https://ui.shadcn.com/docs/cli (HTTP 200).
- shadcn/ui component index (base docs are the default catalogue): https://ui.shadcn.com/docs/components (HTTP 200); radix and aria variants reachable at `/docs/components/radix/button` and `/docs/components/aria/button` (HTTP 200).
- npm registry metadata: https://registry.npmjs.org/@base-ui/react/latest (1.10.0), https://registry.npmjs.org/radix-ui/latest (1.9.1), https://registry.npmjs.org/react-aria-components/latest (1.23.0).
- Installed toolchain: shadcn CLI 4.24.1 (npm `latest`, 2026-12-21); Next.js 16.5.3, React 19.3.1, Tailwind 4.3.3 (`docs/dev/references.md`).
