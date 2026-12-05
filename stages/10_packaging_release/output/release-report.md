# Stage 10 — Packaging & release report

## What shipped

**Release pipeline (`.github/workflows/release.yml`, architecture §5).**
Tag `v*` → `windows-latest` job: `tauri-apps/tauri-action` builds the NSIS
installer (raw workspace exe also collected), assets are named
deterministically (spaces pre-sanitized — GitHub rewrites them otherwise,
which is what broke the first v0.1.0 attempt), `sha256sum -b` produces
`CHECKSUMS.txt`, the step self-gates with `sha256sum -c`, and
`softprops/action-gh-release` publishes a non-draft release with all three
files. Unsigned per `_shared/constraints.md`; **Azure Trusted Signing** is the
named fast-follow.

**Public GitHub Release — v0.1.0** (`https://github.com/niklan1110/windows-11-taskbar-redesign/releases/tag/v0.1.0`, repo made public as F6 requires):

| Asset | Size |
|---|---|
| `Win11-Taskbar-Redesign_0.1.0_x64-setup.exe` (NSIS) | ~4 MB |
| `win11-taskbar-redesign-portable.exe` | ~17 MB |
| `CHECKSUMS.txt` | 64-hex digests, `sha256sum -b` format |

## Verification

- `cargo test -p core-updater --test roundtrip -- --ignored` against the live
  release (3 passed): `0.0.8 → v0.1.0` reports `Ready` with the downloaded
  portable exe hashing to the published digest; same-version check returns
  `UpToDate`; tampered download → `ChecksumMismatch`, file deleted.
- Independent shell check: `sha256sum -c CHECKSUMS.txt` on freshly downloaded
  assets → `OK` for every file (final run below).
- `ci.yml` core job green on `main`; Windows CI build green.

## Update path from here

Any build with `CARGO_PKG_VERSION < 0.1.0` (e.g. the earlier artifacts) sees
`update_available: true`, downloads the portable exe, verifies SHA-256 against
`CHECKSUMS.txt`, and only then offers install. Next release = bump
`version` in `app/Cargo.toml` workspace + `tauri.conf.json`, commit, `git tag
vX.Y.Z && git push origin vX.Y.Z`.

## Known gaps / owner-side items

- Owner to run `win11-taskbar-redesign-portable.exe` on Windows 11 for the
  runtime confirmations listed in stage 05–09 checks (bar placement, clicks,
  tray, hotkey, live COM file search, Ollama demo).
- Code signing remains the one named fast-follow (SmartScreen prompt today).
