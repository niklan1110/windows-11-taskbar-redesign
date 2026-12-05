pass — public GitHub Release v0.1.0 published with both artifacts + CHECKSUMS.txt; update path 0.0.x → 0.1.0 verified end to end (automated; owner desktop confirmation delegated per 2026-12-05 autonomous-run instruction).

Evidence:

- `https://github.com/niklan1110/windows-11-taskbar-redesign/releases/tag/v0.1.0` — non-draft, non-prerelease, on tag `v0.1.0`; repo public (F6).
- Assets: `Win11-Taskbar-Redesign_0.1.0_x64-setup.exe` (4 017 527 B), `win11-taskbar-redesign-portable.exe` (17 140 736 B), `CHECKSUMS.txt`.
- Independent integrity check: fresh download of all three, `sha256sum -c CHECKSUMS.txt` → `OK` for every asset (asset-name/checksum-line mismatch found in the first attempt — GitHub space→dot rewriting — fixed in the workflow with pre-sanitized names + a `sha256sum -c` self-gate before upload).
- In-app update simulation: `cargo test -p core-updater --test roundtrip -- --ignored` → 3 passed: `0.0.8 → v0.1.0` yields `Ready` with the downloaded portable exe hashing to the published digest (never-installed-unverified invariant holds), same-version → `UpToDate`, tampered byte → refused + deleted.
- Release workflow run: completed/success; `ci.yml` core job green on `main`.

Owner-runtime item pending: double-click the portable exe on Windows 11 and confirm the bar at screen bottom + Settings → Updates shows "up to date".
