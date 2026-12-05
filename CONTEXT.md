# Windows 11 Taskbar Redesign - the pipeline

The flow in one line: research what a better taskbar needs, design four distinct concepts and pick one, design the Rust architecture, scaffold the app.

| Stage | Job |
|---|---|
| `01_research` | spec plus taskbar gap research |
| `02_design` | four concepts with screenshots |
| `03_architecture` | Rust, updates, search, AI plan |
| `04_scaffold` | buildable app skeleton |
| `05_shell_scaffold` | bar window + Chrome Bloom UI |
| `06_search` | apps + files + calc pipeline, search panel |
| `07_ai_voice_seam` | providers, chat, search tool, voice stub |
| `08_tray_mirror` | best-effort tray bridge |
| `09_updates` | end-to-end in-app updates |
| `10_packaging_release` | CI artifacts + first public release |

Each stage's own `CONTEXT.md` holds its inputs, outputs and check.

Factory (stable, every run): `_shared/constraints.md`
Product (new each run): each stage's `output/`

Status is whatever exists: a stage is complete when its `output/` holds an artifact and any `check.md` there says pass. A placeholder that only keeps the empty folder in git does not count.

Stages 05–10 were cut from `03_architecture/output/architecture.md` §7 and approved by the owner on 2026-12-05.
