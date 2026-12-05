# Windows 11 Taskbar Redesign - the pipeline

The flow in one line: research what a better taskbar needs, design four distinct concepts and pick one, design the Rust architecture, scaffold the app.

| Stage | Job |
|---|---|
| `01_research` | spec plus taskbar gap research |
| `02_design` | four concepts with screenshots |
| `03_architecture` | Rust, updates, search, AI plan |
| `04_scaffold` | buildable app skeleton |

Each stage's own `CONTEXT.md` holds its inputs, outputs and check.

Factory (stable, every run): `_shared/constraints.md`
Product (new each run): each stage's `output/`

Status is whatever exists: a stage is complete when its `output/` holds an artifact and any `check.md` there says pass. A placeholder that only keeps the empty folder in git does not count.

Later stages (component implementation, search, AI assistant, voice, packaging) are deliberately not scaffolded yet — they get cut from `03_architecture`'s output once the architecture is approved.
