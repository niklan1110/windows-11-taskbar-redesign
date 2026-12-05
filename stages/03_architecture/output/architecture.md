# Architecture — Windows 11 Taskbar Redesign (Chrome Bloom)

Inputs honored: `../01_research/output/spec.md` (F1–F8), `../02_design/output/check.md` (pass, chosen `chrome-bloom`), `../02_design/output/concepts/concept-chrome-bloom.md`, `../../_shared/constraints.md`.

## 1. Open decision resolved — packaging & signing

The last open item in `_shared/constraints.md`.

| Candidate | Evidence | Verdict |
|---|---|---|
| **Tauri bundler → NSIS installer + portable .exe, unsigned, SHA-256 `CHECKSUMS.txt` published per release** | Spec F6 already mandates checksum-before-install; Tauri's bundler produces NSIS + portable targets out of the box on `windows-latest` CI; unsigned is exactly how ExplorerPatcher and similar customizer tools ship v1 | **Picked for v1** — zero cost, zero org-verification delay; SmartScreen "More info → Run" is acceptable for a self-installing power-user tool |
| Authenticode OV/EV certificate | Removes SmartScreen warning; EV gives instant reputation; costs ~$100–400/yr and needs entity validation | Deferred — fast-follow once the project has a legal entity/budget |
| **Azure Trusted Signing** | Microsoft's ~$10/mo code-signing for OSS; requires verified publisher identity | **Fast-follow target** (recorded in constraints) — best cost/signal once org verification is possible |

**Pick: unsigned NSIS + portable with published SHA-256 for v1; Azure Trusted Signing as the named fast-follow.** The copy of this fact lives in `_shared/constraints.md`.

## 2. System shape

One Tauri 2.x app: Rust core process + WebView2 windows rendering the Chrome Bloom UI (Vite + TypeScript frontend; prototype HTML/CSS ports 1:1 — no UI framework needed, keeping idle memory toward the <150 MB budget, F8).

```
┌─────────────────────────── Rust core ───────────────────────────┐
│ shell ─ search ─ ai ─ voice(trait) ─ updater ─ settings ─ tray  │
└──────┬──────────────────────────────────────────────────────────┘
       │ tauri commands + events (serde JSON)
┌──────┴──────── WebView2 (Chrome Bloom) ─────────────────────────┐
│ bar window (per monitor) · search window · settings window      │
└──────────────────────────────────────────────────────────────────┘
```

## 3. Components & data flow

### 3.1 Taskbar shell (`core-shell`)
- One borderless, transparent, always-on-top, skip-taskbar window per monitor (`WS_EX_TOOLWINDOW`, no activation stealing), positioned via `monitor::all()` + F1's position/alignment/scale settings; auto-hide = window slides off-edge + thin reveal-zone hook.
- Frontend renders Chrome Bloom: metal bar, steel slots with **original brand icons** (extracted per-app via `windows` crate `IExtractImage`/`SHGetIconOverlayInfo`, cached as PNGs under `%LOCALAPPDATA%`), amber running bars, tray cluster, clock.
- Running-window tracking: `SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE / NAMECHANGE)` → window list model → tauri event → bar repaints (120ms throttle).
- Click semantics: focus/minimize via `SetForegroundWindow`/`ShowWindow`; right-click menus are a frontend surface (custom, per F3 menus) hitting `core-shell` commands (close, pin, run-as-admin).
- Fullscreen-game safety (F8): on `EVENT_SYSTEM_MINIMIZESTART`-class signals or a detected exclusive-fullscreen foreground window, auto-hide the bar — this also solves flicker; validated as an explicit scaffold-stage test task.
- Crash safety (T6): bar is stateless — all persistent state is JSON on disk; an external watchdog tray process (`core-shell` spawns a minimal second instance) restarts it on exit.

### 3.2 Search pipeline (`core-search`)
- **App index**: Start-Menu `.lnk` walk + UWP enumeration (`IAppListEntries` via `windows` crate); aliases resolved, icons deferred; rebuilt on FS watch.
- **File index**: OS Windows Search (locked) via COM `CSearchQueryHelper` (`ISearchQueryHelper`) — SQL-ish query, top-25, 120 ms budget with timeout degradation (apps still return).
- **Ranking**: unified `Result { kind, score, … }`; fuzzy match via `nucleo` (neovim's matcher); app score = match × recency × frequency (frequency DB in `redb`, single-file embedded KV under `%APPDATA%`).
- **Calculator/units**: inline eval (`meval`) + `uom`-based conversions — detected by parse failure → fall through to index search.
- Flow: UI keystroke → IPC `search(query, sources)` → fan-out (apps, files, [calc]) → merge → stream ranked results back (`search:results` events, apps first to hit <150 ms perceived).

### 3.3 AI assistant (`core-ai`)
- `trait ChatProvider { async fn stream(&self, req, tx) -> … }`; two impls: `OpenAiCompat { base_url, key, model }`, `Ollama { base_url, model }` — both over `reqwest` SSE.
- Provider registry in settings (CRUD, active pick, O: "assistant of the user's choice"); keys via `keyring` crate → Windows Credential Manager, never logged (F4).
- Integrated search (F4 must): one read-only tool `local_search(query) → top results with paths`, offered to the model; answers render with citation chips that re-open the file.
- Chat surface lives inside the search panel (per chosen concept's AI band).

### 3.4 Voice seam (`core-voice`)
- `trait VoiceEngine { fn start(&self) -> Result<Stream>; }` + `StubVoiceEngine` returning `Unavailable("not in v1")`; mic button renders the disabled state. v1 ships the trait + button only (locked).

### 3.5 Update path (`core-updater`) — the safety-critical one
1. Settings → Updates → `check()`: `GET https://api.github.com/repos/niklan1110/windows-11-taskbar-redesign/releases/latest` (no auth, no telemetry), semver compare vs `CARGO_PKG_VERSION`.
2. Changelog from `body`; asset selection: portable `.exe` (portable installs) or `update.exe` (NSIS installs ship the installer asset).
3. Download streamed to `%LOCALAPPDATA%\updates\` with progress events; TLS-only.
4. **Integrity verify before anything executes**: SHA-256 of the downloaded file vs `CHECKSUMS.txt` (also a release asset, fetched over HTTPS, pinned to the same release id). Mismatch → delete, error, never offer install.
5. Install: portable → rename-execute trick (old exe → `.old`, new → place, spawn new, self-exit; `.old` cleaned on next launch); NSIS → run installer with `/S`, then `Restart` command.
6. Threat-model note (honest, for the check gate): HTTPS + checksum-from-the-same-source guards corruption and casual CDN tampering; it does **not** defeat a GitHub-compromise adversary — that is what the Azure Trusted Signing fast-follow addresses. v1 gates on the checksum; signing is the named next step.
7. Manual by default; optional background check (daily, only surfaces the tray badge).

### 3.6 Settings (`core-settings`)
- `settings.json` (serde, versioned, atomic write + `.bak`) in `%APPDATA%\win11-taskbar-redesign\`; change events broadcast so bar/search apply live (F7). Sections: Theme (variants of Chrome Bloom), Bar (position/alignment/scale/auto-hide), Tray (mode), Search (sources, web opt-in — default off, F3), AI (providers CRUD + key prompts), Updates (F6), Hotkeys.

### 3.7 Tray mirror (`core-tray`, best-effort per F2)
- Legacy notification-area bridge: listen for `Shell_NotifyIcon` messages via a message-only window + documented compat heuristics; icons rendered in the bar tray cluster; "always show" persisted. Isolated behind a runtime feature flag so instability never takes down the bar; full parity is fast-follow (T5).

## 4. `app/` cargo layout (scaffolded by stage 04)

```
app/
  Cargo.toml            # workspace
  crates/
    app/                # tauri main, window factories, IPC surface, watchdog parent
    core-shell/         # window mgmt, winhooks, running apps, auto-hide
    core-search/        # app index, WinSearch COM, nucleo ranking, calc/units, redb freq DB
    core-ai/            # ChatProvider trait, OpenAiCompat, Ollama, search tool, keyring
    core-voice/         # VoiceEngine trait + stub
    core-updater/       # releases client, download, sha256 verify, install/swap
    core-settings/      # settings schema, persistence, change bus
    core-tray/          # best-effort tray bridge (feature-gated)
  ui/                   # Vite + TS; Chrome Bloom port (bar, search, settings)
  src-tauri/            # tauri config, capabilities, bundler (nsis + portable)
```

## 5. Release pipeline (built in the packaging stage)

GitHub Actions `windows-latest`, tag `v*`: `cargo build --release` + `tauri build --no-bundle` → NSIS + portable targets → `sha256sum` both → `CHECKSUMS.txt` → GitHub Release (notes from tag body). No signing in v1 (§1). The updater consumes exactly these artifacts.

## 6. Risks & validation tasks (owner-visible)
1. **Fullscreen flicker / game interference (F8, T6)** — auto-hide-on-fullscreen policy + `WS_EX_NOACTIVATE` experiment; explicit test in scaffold stage.
2. **Tray mirror instability (T5)** — feature-flagged, crash-isolated; worst case ships dark in v1 without dragging the bar down.
3. **WebView2 idle memory** — single hidden-by-default search/settings webview, `--js-flags` trim; measure against 150 MB early (scaffold CI check).
4. **Windows Search COM quirks** (index disabled, OneDrive placeholders) — probe at startup, degrade to apps-only with a settings hint.

## 7. Proposed next stages (owner approves into `stages/`)
- **05_shell_scaffold** — cargo workspace + tauri window (per-monitor bar), Chrome Bloom UI port, settings foundation, watchdog. Exit: bar renders + pins/clicks work.
- **06_search** — app index + WinSearch + ranking + calc, search panel UI, hotkeys. Exit: F3 demo.
- **07_ai_voice_seam** — provider registry, streaming chat, local-search tool, keyring, voice trait stub. Exit: F4 demo.
- **08_tray_mirror** — best-effort tray bridge, feature flag. Exit: F2 basic.
- **09_updates** — updater crate + settings Updates UI. Exit: F6 round-trip against a real test release.
- **10_packaging_release** — CI pipeline, CHECKSUMS, release hygiene; signing fast-follow decision revisited. Exit: v0.1.0 downloadable from Releases.
