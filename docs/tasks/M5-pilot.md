# M5 — Pilot: Task Cards

Milestone objective: validate pricing accuracy, hardware targets, and real-agency usability in 2–3 agencies; close pilot fixes; reach v1.0 go/no-go.
Depends on M4 verification gate.

---

### M5-P1.1 — Decide Q2 product name/brand/installer identity
- **Responsibility:** Record the product name, brand, and installer identity needed for pilot/release builds.
- **Read:** `docs/PRD.md` §17.3 Q2; `PROGRESS.md`.
- **Create/Change:** decision record in `docs/dev/decisions/` and `docs/dev/architecture.md` if identifier affected.
- **Depends on:** M4 gate.
- **Official docs:** not needed: product decision.
- **Shadcn components:** none.
- **Out-of-scope:** code changes beyond decision record.
- **Done when:** decision recorded with owner/date and implications for bundle identifier/assets.
- **Checks:** review with user; record approval.
- **Docs to update:** dev (`decisions/`).
- **Status:** todo.

### M5-P1.2 — Decide Q6 licensing/distribution model
- **Responsibility:** Record licensing/distribution choices affecting installer and settings.
- **Read:** `docs/PRD.md` §17.3 Q6.
- **Create/Change:** decision record in `docs/dev/decisions/`.
- **Depends on:** M4 gate.
- **Official docs:** not needed: business decision.
- **Shadcn components:** none.
- **Out-of-scope:** implementing licensing if outside v1 scope; implementation tasks only if decided in scope.
- **Done when:** decision recorded; any required build/settings impacts listed as follow-up cards.
- **Checks:** review with user.
- **Docs to update:** dev (`decisions/`).
- **Status:** todo.

### M5-P3.1 — Build pilot Windows installer candidate
- **Responsibility:** Produce an installable Windows pilot build with WebView2 support.
- **Read:** `docs/PRD.md` §5.5, §16; `references/verification.md`; bundle config.
- **Create/Change:** installer/bundle config; pilot artifact; install instructions.
- **Depends on:** M4 gate, M5-P1.1, M5-P1.2.
- **Official docs:** Tauri Windows installer/WebView2 docs for installed version.
- **Shadcn components:** none.
- **Out-of-scope:** final signing/release branding polish (v1.0).
- **Done when:** pilot installer builds on Windows, installs, launches offline, and preserves data location under user data dir.
- **Checks:** build command + clean-machine smoke; report.
- **Docs to update:** dev (`workflows.md`).
- **Status:** todo.

### M5-P5.1 — Benchmark target performance
- **Responsibility:** Measure catalog search, devis calculation, and cold start on target low-end hardware.
- **Read:** `docs/PRD.md` §5.6, AC-17; pilot build.
- **Create/Change:** benchmark script/harness; `docs/dev/pilot/performance.md`.
- **Depends on:** M5-P3.1.
- **Official docs:** not needed.
- **Shadcn components:** none.
- **Out-of-scope:** optimizing before measuring.
- **Done when:** measurements recorded for 5000-item catalog search (≤150 ms), 20-line devis recalculation (≤200 ms), cold start to login (≤3 s); hardware specs documented.
- **Checks:** run benchmark on target PC; paste results.
- **Docs to update:** dev (`pilot/performance.md`).
- **Status:** todo.

### M5-P5.2 — Prepare pilot rollout kit
- **Responsibility:** Assemble onboarding materials and data collection process for pilot agencies.
- **Read:** `docs/PRD.md` §16; `PROGRESS.md`.
- **Create/Change:** `docs/dev/pilot/` rollout checklist, feedback template, parallel-Excel procedure.
- **Depends on:** M5-P3.1.
- **Official docs:** none.
- **Shadcn components:** none.
- **Out-of-scope:** final user manuals (v1.0).
- **Done when:** kit covers install, backup instructions, first-devis target, feedback capture, anonymized devis collection.
- **Checks:** review checklist completeness.
- **Docs to update:** dev (`pilot/`).
- **Status:** todo.

### M5-P5.3 — Run pilot in 2–3 agencies and collect comparisons
- **Responsibility:** Deploy and support real-agency usage, collecting Excel comparisons and anonymized regression fixtures.
- **Read:** `docs/PRD.md` §16; rollout kit; pilot build.
- **Create/Change:** pilot log in `docs/dev/pilot/`; anonymized fixture corpus entries.
- **Depends on:** M5-P5.2.
- **Official docs:** none.
- **Shadcn components:** none.
- **Out-of-scope:** code fixes (triaged to separate cards).
- **Done when:** 2–3 agencies onboarded, usage notes and anonymized devis fixtures collected, issues logged.
- **Checks:** review pilot log against success metrics baseline.
- **Docs to update:** dev (`pilot/`).
- **Status:** todo.

### M5-P5.4 — Validate and correct starter catalog prices (Q5)
- **Responsibility:** Confirm or correct every starter placeholder price with real agencies.
- **Read:** `docs/PRD.md` Q5, §8.1 E1-S2; `M4-P3.6` data; pilot comparisons.
- **Create/Change:** starter catalog data updates + validation notes.
- **Depends on:** M5-P5.3, M4-P3.6.
- **Official docs:** none.
- **Shadcn components:** none.
- **Out-of-scope:** changing engine pricing formulas.
- **Done when:** every starter item validated/updated; remaining placeholders documented; regression tests updated.
- **Checks:** starter data tests; review validation log.
- **Docs to update:** dev (`pilot/`).
- **Status:** todo.

### M5-P6.1 — Obtain accountant review of TVA/legal wording (Q1)
- **Responsibility:** Review the optional informational tax block and legal mentions with a local accountant.
- **Read:** `docs/PRD.md` §9.5, Q1; PDF template strings.
- **Create/Change:** review notes in `docs/dev/pilot/`; template/config wording updates if required.
- **Depends on:** M5-P5.3.
- **Official docs:** none.
- **Shadcn components:** none.
- **Out-of-scope:** implementing timbre/G50/fiscal invoice features.
- **Done when:** review outcome recorded and any required wording changes implemented/verified.
- **Checks:** if wording changed, run PDF tests; record review evidence.
- **Docs to update:** dev (`pilot/`), user docs when created.
- **Status:** todo.

### M5-P5.5 — Triage pilot findings into prioritized fix tasks
- **Responsibility:** Convert pilot defects and feedback into prioritized atomic task cards.
- **Read:** pilot logs; `docs/PRD.md` §16; `PROGRESS.md`.
- **Create/Change:** `PROGRESS.md` and/or this file additions with new fix cards.
- **Depends on:** M5-P5.3.
- **Official docs:** none.
- **Shadcn components:** none.
- **Out-of-scope:** speculative features outside PRD scope.
- **Done when:** every pilot issue has severity, owner, and atomic card or explicit won't-fix with rationale.
- **Checks:** review triage completeness with user.
- **Docs to update:** dev (`PROGRESS.md`).
- **Status:** todo.

### M5-P3.2 — Execute prioritized pilot fixes
- **Responsibility:** Complete each triaged fix card one at a time to verified status.
- **Read:** each fix card; `references/verification.md`; `PROGRESS.md`.
- **Create/Change:** files listed by each fix card.
- **Depends on:** M5-P5.5.
- **Official docs:** per fix card.
- **Shadcn components:** per fix card (MCP/CLI only).
- **Out-of-scope:** unrelated refactors.
- **Done when:** all accepted pilot fix cards are done and verified.
- **Checks:** checks listed on each card; paste results.
- **Docs to update:** per fix card.
- **Status:** todo.

### M5-P5.6 — Measure pilot success metrics at 4 weeks
- **Responsibility:** Evaluate pilot outcomes against PRD success metrics.
- **Read:** `docs/PRD.md` §16; pilot logs; analytics/fixtures.
- **Create/Change:** `docs/dev/pilot/success-metrics.md`.
- **Depends on:** M5-P5.3.
- **Official docs:** none.
- **Shadcn components:** none.
- **Out-of-scope:** fixing issues (covered by fix cards).
- **Done when:** report covers first devis ≤30 min, ≥90% within ±3% after verification, zero data loss, ≥70% jobs logging consumption after 4 weeks; gaps have remediation plan.
- **Checks:** review report against PRD metrics.
- **Docs to update:** dev (`pilot/`).
- **Status:** todo.

### M5-P5.7 — Record validated/revised performance targets
- **Responsibility:** Compare measurements to §5.6 provisional targets and record validated values.
- **Read:** `docs/PRD.md` §5.6; `docs/dev/pilot/performance.md`.
- **Create/Change:** performance validation section in `docs/dev/pilot/performance.md`; any target revision note per PRD provision.
- **Depends on:** M5-P5.1.
- **Official docs:** none.
- **Shadcn components:** none.
- **Out-of-scope:** changing locked PRD silently; record rationale explicitly.
- **Done when:** each §5.6 target marked validated/revised with measurements and hardware basis.
- **Checks:** review against measured data.
- **Docs to update:** dev (`pilot/`).
- **Status:** todo.

### M5-P6.2 — Pilot exit review and v1.0 go/no-go
- **Responsibility:** Review pilot evidence and decide readiness for release.
- **Read:** `docs/PRD.md` §16; pilot reports; `PROGRESS.md`.
- **Create/Change:** go/no-go record in `PROGRESS.md`/`docs/dev/pilot/`.
- **Depends on:** M5-P5.6, M5-P5.7, M5-P3.2.
- **Official docs:** none.
- **Shadcn components:** none.
- **Out-of-scope:** starting v1.0 release tasks before go decision.
- **Done when:** decision recorded with open risks, validated catalog state, and release blockers (if any).
- **Checks:** review sign-off with user.
- **Docs to update:** dev (`PROGRESS.md`).
- **Status:** todo.
