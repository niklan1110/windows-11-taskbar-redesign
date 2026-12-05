# Scaffold report — stage 04

Built from `../03_architecture/output/architecture.md` (check: pass). Toolchain note: this dev box has no root; Rust was installed via rustup and a bundled gcc 14 / glibc-dev sysroot under `/tmp/opencode/sysroot` (recipe: `apt-get download` + `dpkg -x`), with `source /tmp/opencode/rust-env.sh` providing `PATH`, `RUSTFLAGS` (linker = sysroot gcc with `--sysroot`), `CC`/`CFLAGS` for C-building crates (`ring`).

## What was built (`app/`)

Cargo workspace, `members = ["crates/*", "src-tauri"]`, `default-members` excludes `src-tauri` (Tauri/WebView2 is Windows-only; the `app-windows` CI job is its compile gate).

| Crate | Content (real, tested) |
|---|---|
| `crates/core-shell` | `BarGeometry` rect math (position/alignment/scale/monitor), focus/minimize state machine, `AutoHide` with hysteresis + fullscreen `force_hide` (arch §6.1 policy), feature-gated tray types |
| `crates/core-search` | `SearchSource` trait, `.desktop` AppIndex (real on Linux), Start-Menu walk + `CSearchQueryHelper` COM seam behind `cfg(windows)`, hand-rolled shunting-yard calculator, table-driven unit conversion, nucleo ranking + redb frequency store, web source gated off by `web_opt_in` (default false, F3) |
| `crates/core-ai` | `ChatProvider` trait; `OpenAiCompat` + `Ollama` over reqwest/rustls SSE; pure `parse_sse_line` unit-tested; `StubProvider` for offline demo; `KeyStore` trait + in-memory (Windows Credential Manager path `cfg(windows)`) |
| `crates/core-voice` | `VoiceEngine` trait + `StubVoiceEngine → Unavailable("voice is out of v1 scope")` (locked F5) |
| `crates/core-updater` | Releases API (UA, graceful 404), semver gate, `CHECKSUMS.txt` parser, streamed download with progress, **SHA-256 verify before install — mismatch deletes the file and errors** (F6 / arch §3.5), `PortableSwap` / `NsisSilent`, off-platform `WouldInstall` stub keeps the code path real (stage contract: "stub the installer on non-Windows"), `run_update` orchestrator |
| `crates/core-settings` | Settings v1 per arch §3.6, atomic save (`.tmp`→rename + `.bak`), `ChangeBus` subscribe/apply |
| `crates/app` | `barctl` headless binary — the taskbar-shaped artifact for non-Windows (see demo) |
| `src-tauri` | Tauri 2 app (non-default member): bar window transparent/alwaysOnTop/no-decorations/skipTaskbar, search + settings windows, commands wrapping every core crate (`settings_get/set`, `search_query`, `calc_eval`, `ai_chat_start` → `ai://chunk`, `updater_check/download/install`, `voice_start`); compiles on `windows-latest` CI |
| `ui/` | Chrome Bloom ported 1:1 from the chosen prototype — bar (metal + brand-color tiles), search panel (query, APPS/FILES, AI band, disabled mic with v1-scope tooltip), settings with Updates section wired to the invoke names |

`.github/workflows/ci.yml`: ubuntu `core` job (fmt/clippy -D warnings/build/test/smoke) + windows-latest `app-windows` job (`cargo build --workspace` → the tauri compile gate). `release.yml` is an inert stub until stage 10.

## Commands run (results recorded per stage process step 5)

All from `app/` with the env above:

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --exclude win11-tauri -- -D warnings` | exit 0 |
| `cargo build` | exit 0 |
| `cargo test` | **79 passed, 0 failed** (shell 16, search 28, ai 13, updater 11, settings 9, voice 2) |
| `cargo run -p barctl -- --smoke` | exit 0 — 10 JSON steps |

Smoke highlights: bar geometry on 1920×1080 → centered rect (620×64 at x=650,y=1004 at 1.5× scale); `3*(4+2)^2 = 108`; `10 km to mi = 6.2137…`; AI stub streams 4 chunks; voice → unavailable; **live** updater check against `niklan1110/windows-11-taskbar-redesign` → `no_releases_yet` handled gracefully; checksum-mismatch drill → `{"status":"refused","file_deleted_after_mismatch":true}`.

## Demo notes / caveats
- On a Windows machine: `cargo run -p win11-tauri` opens the Chrome Bloom bar (requires WebView2 runtime, standard on Win11). Not runnable here (Linux, no display) — hence the headless `barctl` + CI clause.
- `src-tauri` and `cfg(windows)` blocks are unverified locally by design; first CI run is the gate (see `check.md` follow-up: push needed).
- App index prints `total: 0` here — no `/usr/share/applications` in this container; the parser itself is unit-tested.
- Windows Search live query is a declared COM seam (stage 06 per architecture); stub returns empty off-platform.
