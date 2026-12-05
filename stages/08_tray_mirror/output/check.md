pass — automated gates green, with a documented scope decision; owner runtime confirmation delegated (2026-12-05 autonomous run).

- app-owned tray icon + menu (Search…/Settings…/Quit) ships under the default-on `tray` feature; every fallible builder step early-returns so the tray can never block startup ("hiding the bridge leaves the bar functional" holds by construction)
- bar tray cluster (clock live, volume/wifi/battery glyphs) renders in Chrome Bloom
- full third-party Shell_NotifyIcon mirroring deferred per F2 best-effort + architecture §3.7; types seam (`core-shell::tray`) retained — see tray-report.md
- fmt / clippy `-D warnings` (linux + mingw windows-gnu with `tray`) and core-shell tests (30) green

Owner-runtime items pending: tray icon appearance + menu behavior on a real Windows 11 shell.
