# 01_research - spec plus taskbar gap research

One job: produce the approved product spec, grounded in real user complaints about the default Windows 11 taskbar.

## Inputs
- Working (this run): `input/brief.md` (the owner's raw description, captured at kickoff)
- Reference (every run): `../../_shared/constraints.md`

Do NOT load: other stages' outputs, the whole `_shared/` folder, the full questionnaire history.

## Process
1. If an input is missing or empty, stop and say which.
2. Mine user pain points about the stock Windows 11 taskbar from Reddit, forums, reviews, and comparison articles. Every claim in the gap report carries a source link.
3. Write `spec.md`: personas-lite, feature list for taskbar / search / AI assistant / voice / in-app updates, each feature mapped to the pain point it solves or an owner-stated requirement in `constraints.md`. Mark v1 must-have vs. fast-follow.
4. Write `gap-research.md`: findings grouped by theme (search, customization, multi-monitor, performance, ...), each with sources, each with an "opportunity" line.

## Outputs
- `spec.md` -> `output/`
- `gap-research.md` -> `output/`

## Check
A person (the owner) reads both files and confirms: every v1 must-have traces to a real pain point or a stated requirement, and nothing important from `input/brief.md` was dropped. The owner edits in place or says approve; the agent records approval by writing `output/check.md` with first line `pass` (or `fail: <why>`).
