# 04_scaffold - buildable app skeleton

One job: turn the approved architecture into a compiling Rust project skeleton with the update path and search shell wired enough to demo.

## Inputs
- Working (this run): `../03_architecture/output/architecture.md`, `../03_architecture/output/check.md`
- Reference (every run): `../../_shared/constraints.md`

Do NOT load: earlier stages' outputs, design concept files (the chosen one reaches here inside `architecture.md`).

## Process
1. If an input is missing or empty, stop and say which. Stage 03's `check.md` must say `pass`.
2. Create `app/` per the cargo layout in `architecture.md`: taskbar window shell, settings window with the Updates section, search overlay stub, AI provider trait + one stub provider, placeholder theming hooks for the chosen concept.
3. Wire the update path end to end against this repo's GitHub Releases (check → download → verify → install prompt); stub the installer on non-Windows dev machines but keep the code path real.
4. Add CI building `app/` (fmt, clippy, build) and a release workflow shape matching `architecture.md`.
5. Run from the workspace root: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo build` inside `app/`; the commands are the step — record their result.

## Outputs
- `app/` (the cargo project) -> repo root
- `scaffold-report.md` (what was built, commands run, demo notes) -> `output/`

## Check
Script, then person. `_tools/build_check.md`-style verdict: the agent writes `output/check.md` with first line `pass` only if fmt, clippy, and build all exit 0 **and** the app opens a taskbar-shaped window (or the headless CI build artifact exists on non-Windows). The owner then runs the app and either confirms or reopens.
