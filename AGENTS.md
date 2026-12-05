# Windows 11 Taskbar Redesign

A Rust desktop app redesigning the Windows 11 taskbar: rich search (apps, files, AI assistant, voice), in-app updates from GitHub Releases, and a distinctive design. This workspace carries the pipeline from research to a working scaffold; the app code itself lives in `app/` once stage 04 exists.

## Where things live

| Folder | What it holds |
|---|---|
| `stages/` | the pipeline, in execution order |
| `_shared/` | factory: locked decisions and rules, stable every run |
| `_templates/` | blank starters: new work is a copy, not a blank page |
| `_tools/` | scripts the stages call; `node _tools/links.mjs` (or `python _tools/links.py`) checks every link and input path |
| `setup/` | one-time factory configuration |
| `app/` | the Rust project itself (created by stage 04; does not exist yet) |

## Route by what just happened

| If | Go to | Then stop at |
|---|---|---|
| starting a new run | [01_research](stages/01_research/CONTEXT.md) | the stage's check |
| 01's spec + gap research approved | [02_design](stages/02_design/CONTEXT.md) | the stage's check |
| a design concept picked by the owner | [03_architecture](stages/03_architecture/CONTEXT.md) | the stage's check |
| architecture approved | [04_scaffold](stages/04_scaffold/CONTEXT.md) | `check.md` says pass |
| asked for status | scan `stages/*/output/` and any `check.md` | report what exists |
| setting up for a new user | [questionnaire](setup/questionnaire.md) | answers written to `_shared/` |

## The one rule

Nothing moves to the next stage until the last one's check passes.
