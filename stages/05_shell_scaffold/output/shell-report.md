# Stage 05 — Shell scaffold report

## What shipped

**Bar placement (F1).** The `bar` window is created hidden (`tauri.conf.json`:
`visible: false`, no `center`) and `position_bar()` in `src-tauri/src/main.rs`
places it at the configured screen edge using physical pixels from the primary
monitor: `Settings.bar.position` (Bottom/Top/Left/Right), `alignment`
(Left/Center/Right), `scale` (0.75–1.5), monitor `scale_factor`, 12-logical-px
margin, always-on-top. Re-applied on every `settings_set` and on demand via
`bar_reposition`.

**Interactive Chrome Bloom bar (`app/ui/bar.js`).** Tiles render from
`Settings.pins` (new `pins: Vec<Pin>` in core-settings) with real icons via
`app_icon` (SHGetFileInfo → PNG → base64) and SVG fallback tiles;
`window_list` is polled every 1000 ms and drives the amber running bars
(exe-basename or title match); click = focus / minimize-if-focused / launch;
tile right-click menu (Open, Open as administrator, Close window, Unpin);
bar-background menu (Search…, Settings…, Check for updates…, Quit); live
clock. All Chrome Bloom tokens preserved (metal pill, brand-color icons,
amber `#ea580c`).

**Win32 backend (`crates/core-shell/src/platform/`).** `windows_impl.rs`:
`EnumWindows` enumeration (visible, titled, non-tool-window, own windows
filtered), `SetForegroundWindow`/`SW_RESTORE` focus, `SW_MINIMIZE`,
`PostMessageW(WM_CLOSE)`, `ShellExecuteW` launch (`open`/`runas`),
`SHGetFileInfoW`+`GetDIBits` icon→PNG. `stub.rs` keeps every no-op path
testable on Linux. Public contract pinned by `contract_signatures_hold`.

**IPC surface.** New commands: `launch_app`, `window_list/focus/minimize/close`,
`app_icon`, `open_result` (web items only with `web_opt_in`, F3),
`open_search/close_search/open_settings/app_quit/bar_reposition`. Search panel
hides on blur; `withGlobalTauri` enabled for the bridge.

## Verification

| Gate | Result |
|---|---|
| `cargo fmt --all -- --check` | pass |
| `cargo clippy --workspace -- -D warnings` (Linux) | pass |
| `cargo clippy --workspace --target x86_64-pc-windows-gnu -- -D warnings` (mingw cross — covers all `cfg(windows)` code incl. win11-tauri) | pass |
| `cargo test` (13 suites, 101 tests) | pass |
| `build-windows.yml` dispatch run on `545b725` | SUCCESS — NSIS setup + raw exe artifacts |
| JS syntax (`bun` `new Function`) for bridge/bar/search/settings.js | pass |

## Known gaps / owner-side items

- Windows-runtime confirmation (bar bottom-center, click-to-focus, drag
  behaviors) needs the owner to run the artifact — automated gates cover
  compile/type/unit only.
- Auto-hide reveal (`AutoHide` state machine) is unit-tested in core-shell but
  not yet wired to mouse-edge events in the shell — follow-up.
- Hover thumbnails (F1 stretch) not in v1.
