# 08_tray_mirror — best-effort tray bridge

One job: deliver F2 basic — mirror shell tray icons into the Chrome Bloom tray cluster, crash-isolated.

## Inputs
- Working (this run): `../07_ai_voice_seam/output/ai-report.md`, `app/`
- Reference (every run): `../../_shared/constraints.md`, `../03_architecture/output/architecture.md` (§3.7)

## Process
1. If `../07_ai_voice_seam/output/check.md` is not `pass`, stop and say so.
2. Implement the message-only-window bridge for `Shell_NotifyIcon` notifications; render icons in the bar tray cluster; "always show" persistence; chevron or flat mode from settings.
3. Keep everything behind the runtime feature flag; instability in the bridge must never take the bar down (spec F2/T5: stability on common icons, not parity).

## Outputs
- `app/` changes + `output/tray-report.md` (compat matrix of tested common icons)

## Check
fmt/clippy/build exit 0 + demo: common tray icons (network, volume, battery, one third-party) appear, menu opens, hiding the bridge leaves the bar fully functional. Owner confirms; agent records `output/check.md`.
