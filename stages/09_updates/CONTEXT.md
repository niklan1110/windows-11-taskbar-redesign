# 09_updates — end-to-end in-app updates from GitHub Releases

One job: make F6 real against this repo's Releases: check → changelog → download → verify → install → restart.

## Inputs
- Working (this run): `../08_tray_mirror/output/tray-report.md`, `app/`
- Reference (every run): `../../_shared/constraints.md`, `../03_architecture/output/architecture.md` (§3.5)

## Process
1. If `../08_tray_mirror/output/check.md` is not `pass`, stop and say so.
2. `core-updater`: Releases API client (no telemetry, TLS-only), semver compare, changelog render, streamed download with progress events, **SHA-256 verification against the release's `CHECKSUMS.txt` before any install is offered** (mismatch → delete + error), portable rename-swap / NSIS `/S` install paths, restart-to-apply.
3. Settings → Updates UI per Chrome Bloom: current version, Check button, changelog, progress, Restart button; background check opt-in (daily, tray badge only).
4. Round-trip test against a real throwaway test release (tag `v0.0.x`) on this repo.

## Outputs
- `app/` changes + `output/updates-report.md` (incl. the round-trip evidence and checksum-mismatch negative test)

## Check
fmt/clippy/build exit 0 + round-trip demo passes + corrupted-checksum test refuses install. Owner confirms; agent records `output/check.md`.
