# Dual Documentation
```
docs/
  dev/
    PROGRESS.md        phase, task list with status, next task, open issues
    architecture.md    layers, feature boundaries, IPC/API contracts
    decisions/         ADR-001-*.md
    references.md      official URL, version, date checked
    design.md          locked design
    components.md      installed shadcn components
    workflows.md       setup, run, test, build, CLI commands
  user/
    getting-started.md install and first run
    features.md        one section per feature
    settings.md        settings and shortcuts
    troubleshooting.md symptom -> cause -> fix
```
Create a file when it first has real content, except PROGRESS.md (first task).
User docs: plain language, no code internals, describe only features that work.

## PROGRESS.md
Current: P<x>.<y>
| Task | Title | Status | Verified |
|---|---|---|---|
Locked design: none | #<n>
Blockers:
