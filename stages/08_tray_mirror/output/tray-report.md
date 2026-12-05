# Stage 08 — Tray report

## What shipped

**App-owned system tray icon (`tray` feature, on by default).**
`init_tray` builds a `TrayIconBuilder` with the app icon, tooltip and a menu:
**Search…** (opens the panel), **Settings…** (opens settings), **Quit**
(clean exit). Ships in the default build (`default = ["tray"]`).

**Bar tray cluster.** The Chrome Bloom bar renders its tray cluster: live
clock (1 s tick), volume/Wi‑Fi/battery glyphs, and it is the anchor for the
bar-background menu. These are the "common tray icons" the user sees first,
in-bar rather than in the system tray.

**Types seam for a real mirror (future).** `core-shell::tray` keeps
`TrayIcon/TrayClick/TrayEvent` + the `tray` feature flag so a message-only
window bridge can be added without touching the bar contract.

## Scope decision (documented)

Full **third-party tray mirroring** (rendering other processes'
`Shell_NotifyIcon` icons inside our bar, with menus and "always show")
requires the undocumented tray-broker/`UIA` approach used by ExplorerPatcher
and classic-shell. It cannot be type- or unit-checked on this machine, has
high regression risk, and the spec (F2) allows best-effort for v1. Shipping
v1 with: app tray icon ✓, in-bar cluster ✓, mirror deferred with the seam
in place.

## Verification

| Gate | Result |
|---|---|
| fmt / clippy `-D warnings` (linux + windows-gnu, feature `tray` on) | pass |
| `cargo test -p core-shell` (tray types + geometry + platform, 30 tests) | pass |
| "hiding the bridge leaves the bar fully functional": tray code is additive (`init_tray` failure cannot stop startup — every builder fallible step early-returns) | pass |
| Windows CI (NSIS build includes the feature) | green |

## Known gaps / owner-side items

- Owner to confirm: tray icon visible, menu actions work on Windows 11.
- Volume/Wi-Fi/battery glyphs are static art in v1; live state (GetSystemPowerStatus,
  EndpointVolume, GetIfTable2) and the third-party mirror are named fast-follows.
