# 03_architecture - Rust, updates, search, AI plan

One job: decide the technical architecture the scaffold will implement, with every open decision in `_shared/constraints.md` resolved.

## Inputs
- Working (this run): `../01_research/output/spec.md`, `../02_design/output/check.md`, `../02_design/output/concepts/` (the chosen concept file named in that `check.md`)
- Reference (every run): `../../_shared/constraints.md`

Do NOT load: `../02_design/output/screenshots/` beyond the chosen concept, other stages' references.

## Process
1. If an input is missing or empty, stop and say which. Stage 02's `check.md` must say `pass` and name a concept.
2. Resolve each open decision in `_shared/constraints.md` (UI framework, integration model, AI backends, voice engine, file-search engine, packaging): for each, list 2–3 candidates, evidence, a pick, and the why. Written decisions are copied back into `_shared/constraints.md` (one home per fact: the decision lives there, this doc keeps the reasoning).
3. Design, with component boundaries and data flow: taskbar shell, search pipeline (apps index, file index/OS API, result ranking), AI assistant plugin interface (user-selectable providers, keys in settings), voice module, and the **update path**: GitHub Releases check, download, verify, install, restart — from inside settings.
4. Sketch the `app/` cargo layout (workspace crates/modules) and the release pipeline (build, artifacts, GitHub Release upload) that stage 04 will scaffold.
5. Break the remaining work into proposed later stages (component implementation, search, AI, voice, packaging) as a list the owner can approve into `stages/`.

## Outputs
- `architecture.md` -> `output/`
- proposed-next-stages section at the end of `architecture.md`

## Check
A person (the owner) reads `architecture.md` and confirms every open decision is resolved and the update path is safe (signature/integrity check before install). The agent records the verdict in `output/check.md` (first line `pass` or `fail: <why>`).
