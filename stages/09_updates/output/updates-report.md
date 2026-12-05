# Stage 09 — Updates report

## What shipped

**Three-step update flow (`core-updater`), UI-wired (F6).**

1. **Check** — `fetch_latest(client, OWNER_REPO)` hits
   `api.github.com/repos/{repo}/releases/latest`; `is_newer` compares semver
   (tolerating a leading `v`) against `CARGO_PKG_VERSION`. `NoReleases` maps to
   a graceful "nothing to check yet" rather than an error, matching `barctl`.
2. **Download** — the release's `CHECKSUMS.txt` is fetched first, then the
   binary asset streamed to a staging dir with `updater://progress`
   `{done,total}` events for the settings progress bar; user agent
   `win11-taskbar-redesign-updater`.
3. **Verify-then-install** — `verify_file` recomputes SHA-256 and compares to
   `CHECKSUMS.txt`; a mismatch **deletes the file and errors**, so
   `install()` is only reachable with a verified path. `updater_install`
   refuses with "download and verify first — never install an unverified
   file" when no verified artifact is stashed.

**Settings UI.** Version, Check, rendered changelog, Download with progress
bar, Install with a result toast (`swapped` / `would_install`), plus a
background-check toggle.

## Verification — live round-trip

`crates/core-updater/tests/roundtrip.rs` (`#[ignore]`, real network) run against
a real GitHub release (`v0.0.9`, published for this purpose with a
`win11-taskbar-redesign-portable-*.exe` asset and matching `CHECKSUMS.txt`):

| Test | Result |
|---|---|
| `round_trip_downloads_and_verifies_real_release` — fetch → download → hash on disk equals the published digest → install stub reports swapped/would-install; `stage:verify` recorded | **pass** |
| `uptodate_for_current_version` — `0.0.9` vs latest `v0.0.9` → `UpToDate` | **pass** |
| `tampered_file_is_refused_and_deleted` — flip one byte after download → `ChecksumMismatch`, file deleted, clean re-download still hashes as published | **pass** |

Plus the pre-existing offline suite: checksum parsing (`sha256sum -b`
`*name` form, comments, bad digests), `is_newer` semver edges,
`binary_asset`/`checksums_asset` selection, download progress accounting,
install strategies (Linux → `WouldInstall`). `fmt`/`clippy -D warnings` green on
both targets.

## Known gaps / owner-side items

- The portable *swap* (rename old exe, move new one in, restart hint) is
  exercised on Linux only as `WouldInstall`; the real swap needs the owner to
  run the portable exe and update it once `v0.1.0` is published.
- NSIS silent install path exists in `core-updater` but v1 ships the portable
  flow as default.
