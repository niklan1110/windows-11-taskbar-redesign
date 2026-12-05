# Spec — Windows 11 Taskbar Redesign v1

Status: draft, awaiting owner check. Pain-point refs `T#` point at [gap-research.md](gap-research.md); owner requirements `O#` trace to [../input/brief.md](../input/brief.md) and `_shared/constraints.md`. Locked stack: Tauri + Rust, overlay-first, Windows Search API, OpenAI-compatible + Ollama (see `../../../_shared/constraints.md`).

## Who it's for
- **Customizer** (from T1/T3/T8): wants stock look killed, position/size/menus controlled. Today: installs ExplorerPatcher or pays Stardock.
- **Search-first power user** (T4): lives in Win+S, hates Bing/ads, wants instant local results + AI on their own terms.
- **Clean-desktop minimalist** (T7): wants zero noise, beautiful bar, nothing they didn't enable.

## Definition of done (v1)
A Tauri app on Windows 11 that: shows a designed overlay taskbar (chosen concept from stage 02), launches apps and finds files instantly, reaches a user-configured AI assistant, self-updates from this repo's GitHub Releases inside Settings — and feels faster and calmer than stock. All v1 features below pass on a 1080p single-monitor machine, <150 MB RAM idle, no flicker.

## Features

### F1. Taskbar shell — v1 must
Overlay always-on-top bar rendering the chosen design concept; **position bottom/top/left/right** (T1), left/center/right alignment, icon-size scale, auto-hide with reveal zone, transparency/blur per theme, per-monitor instances (T1). Pinned apps + running windows with focus/minimize on click, hover preview (T2), grouping toggle + optional compact labels (T2), rich right-click menus on bar/apps/tray (T3). Crash-safe: process death leaves desktop untouched, watchdog auto-restarts (T6).

### F2. Tray mirror — v1 best-effort
Mirrors shell tray icons with user "always show" persistence, chevron or flat mode (T5). Known-hard area for overlay apps; v1 commits to stability on common icons, not 100% parity. v1 must (basic), parity = fast-follow.

### F3. Search — v1 must, product soul
Single hotkey/Click opens the search surface from the bar. **Local-first, zero ads** posture (T4):
- apps: Start-menu/Store app enumeration, instant fuzzy ranking, recents + frequency boost.
- files: via **Windows Search API** (locked decision), type-aware results.
- web: only when user explicitly opts in (no silent Bing, opposite of stock, T4).
- calculator/unit conversion inline.
Results keyboard-navigable (arrows/Enter/Ctrl+Enter for admin), sectioned apps/files/AI.

### F4. AI assistant — v1 must
- Provider registry: any **OpenAI-compatible endpoint + Ollama** (locked); name, base URL, key, model per provider; pick active one in settings (O: "assistant of user's choice").
- Chat surface inside the search panel; selection→"ask about this file/app" actions.
- Integrated search: assistant can be granted a tool that runs F3 local search and cites results (owner asked "maybe integrated search in it" → v1 must, read-only tool).
- Keys stored in OS credential manager, never in logs.

### F5. Voice seam — v1 stub only (locked)
Mic button rendered in search (designs it into concepts) with "not yet" state and a trait/API seam; no STT shipped v1. Fast-follow: local Whisper.

### F6. In-app updates — v1 must (O: "clear update download path inside app settings")
Settings → Updates section: current version, "Check for updates" against **this repo's GitHub Releases**, changelog from release notes, download with progress, **integrity verify (SHA-256 checksum published with release)** before install prompt, restart-to-apply. Manual by default, optional background check. No telemetry in the update path.

### F7. Settings — v1 must
Theme (chosen concept's variants), bar position/size/alignment, auto-hide, tray mode, search sources & web opt-in, AI providers CRUD, updates section. Persisted JSON in `%APPDATA%`, live-apply without restart where possible.

### F8. Performance & polish — v1 must
Idle <150 MB, search results visible <150 ms for local sources, no flicker on fullscreen games (validation task in stage 03, T6), global hotkeys, dark/light per theme.

## Fast-follow (v1.x, sequenced not cut)
File→app drag-and-drop onto bar (T2) · tray full parity (T5) · notification-center replacement (thin research pass first, T7) · voice with local Whisper (F5) · jump lists · per-monitor different positions (pcmasterrace thread) · winget distribution + signed installers (open decision in `_shared/constraints.md`).

## Explicit non-goals v1
Full Explorer/taskbar replacement (deferred by design to v2 epic — see constraints) · widgets/weather/any content surface (T7 is the anti-requirement) · telemetry/analytics · bundled cloud services.
