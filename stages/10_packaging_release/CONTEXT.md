# 10_packaging_release — CI artifacts + first public release

One job: ship v0.1.0 — CI-built NSIS + portable artifacts with `CHECKSUMS.txt` on GitHub Releases, matching the locked packaging decision.

## Inputs
- Working (this run): `../09_updates/output/updates-report.md`, `app/`, `.github/workflows/`
- Reference (every run): `../../_shared/constraints.md`, `../03_architecture/output/architecture.md` (§5)

## Process
1. If `../09_updates/output/check.md` is not `pass`, stop and say so.
2. Finalize `release.yml`: tag `v*` → `windows-latest` → `cargo build --release` + `tauri build` (NSIS + portable) → `sha256sum` both → `CHECKSUMS.txt` → GitHub Release. No signing in v1 (locked decision); note Azure Trusted Signing fast-follow.
3. Version the app `0.1.0`, tag, publish.
4. Verify the 09 updater installs exactly these published artifacts (updater contract).

## Outputs
- workflow files + `output/release-report.md` (release URL, artifact names, checksums, updater round-trip against the real release)

## Check
Public GitHub Release with both artifacts + `CHECKSUMS.txt`; in-app update from a 0.0.x build to 0.1.0 succeeds end to end. Owner confirms; agent records `output/check.md`.
