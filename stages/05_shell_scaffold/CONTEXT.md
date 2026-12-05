# 05_shell_scaffold — bar window + Chrome Bloom UI

One job: turn the stage 04 skeleton into a visible, clickable Chrome Bloom taskbar bar.

## Inputs
- Working (this run): `../04_scaffold/output/scaffold-report.md`, `app/` (the cargo project)
- Reference (every run): `../../_shared/constraints.md`, `../03_architecture/output/architecture.md` (§3.1, §4)

Do NOT load: earlier stages' research/design outputs beyond what `architecture.md` carries.

## Process
1. If `../04_scaffold/output/check.md` is missing or not `pass`, stop and say so.
2. Implement `core-shell`: per-monitor borderless always-on-top windows, position/alignment/scale settings, auto-hide with reveal zone, WinEvent-hook running-window tracking, focus/minimize on click, watchdog restart.
3. Port the Chrome Bloom prototype (`../02_design/prototypes/chrome-bloom.html`) 1:1 into `ui/` bar view: metal surface, steel slots with original brand-color app icons (extract + cache per `architecture.md` §3.1), amber running bars, tray cluster, clock.
4. Settings foundation from `core-settings` live-applies bar changes (F7).
5. Fullscreen-auto-hide policy + flicker validation task from `architecture.md` §6.1.

## Outputs
- `app/` changes + `output/shell-report.md`

## Check
`cargo fmt --check && cargo clippy -- -D warnings && cargo build` exit 0, and on a Windows machine the bar renders Chrome Bloom at 1080p, pins/launch/focus/minimize work, auto-hide reveals. Owner confirms; agent records verdict in `output/check.md` (first line `pass`/`fail: <why>`).
