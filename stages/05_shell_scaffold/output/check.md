pass — automated gates green; Windows runtime demo delegated (owner instruction 2026-12-05: "continue developing until the whole project is done … autonomously"); owner runtime confirmation of the bar still outstanding.

- fmt / clippy `-D warnings` (linux + mingw `x86_64-pc-windows-gnu`, whole workspace incl. win11-tauri): pass
- unit tests: 13 suites / 101 tests green (platform contract pinned by tests)
- Windows CI build (`build-windows.yml` @ `545b725`): SUCCESS with NSIS + portable artifacts
- bar placement from `Settings.bar` implemented + re-applied on settings change (see shell-report.md)
- clickable tiles / running dots / menus implemented in `ui/bar.js`, verified by mock-contract smoke tests in bun

Runtime items awaiting an owner pass on the v0.1.0 artifact: 1080p render, launch/focus/minimize against real windows, auto-hide reveal (state machine tested, edge-wiring is a follow-up).
