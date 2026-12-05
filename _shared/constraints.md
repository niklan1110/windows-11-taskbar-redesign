---
status: living
updated: 2026-12-05
---
# Locked decisions — the factory constraints

Hard constraints the owner has stated. Every stage must honor these; changing one means editing this file and re-checking any stage that relied on it.

## Platform & stack
- The app is written in **Rust** (owner-locked). UI framework choice is open — decided in `stages/03_architecture/output/architecture.md`.
- Target: **Windows 11** desktop.
- Repo: `https://github.com/niklan1110/windows-11-taskbar-redesign` (this workspace's root).

## Product requirements (owner-stated)
1. **Taskbar redesign**: a taskbar replacing/overlaying the Windows 11 one — visual design is a first-class deliverable, not an afterthought.
2. **In-app updates**: a clear update/download path inside app settings, pulling releases from this repo's GitHub Releases page.
3. **Search**: works like the normal Windows search bar — searches across **apps and files** — plus:
   - a pluggable **AI assistant of the user's choice**,
   - optionally search integrated into that assistant,
   - optionally a **voice assistant** component.
4. **Design bar**: at least **4 meaningfully different design concepts**, grounded in UI references from 21st.dev and Refero (real references, different elements and animation approaches — not four recolors), each delivered with **screenshots** for the owner to compare.

## Research requirement
Before finalizing the spec, gather what users commonly find **missing or annoying in the default Windows taskbar** (Reddit, forums, reviews) and fold supported findings into the spec with sources.

## Open decisions (not yet locked — answers land here)
- (none — all resolved)

## Resolved 2026-12-05 (stage 03)
- Packaging/signing v1: **unsigned NSIS installer + portable .exe via Tauri bundler, with `CHECKSUMS.txt` (SHA-256) published per GitHub Release**; updater verifies checksum before install. Fast-follow: **Azure Trusted Signing** (~$10/mo, OSS) once publisher identity can be verified; Authenticode OV/EV as alternative if budget allows.

## Resolved 2026-12-05 (owner answers to setup/questionnaire.md)
- Integration model: **overlay first, replacement later** — v1 is an always-on-top bar; tray/integration code behind a seam so a full Explorer-replacement mode is a v2 epic, not a rewrite.
- UI framework: **Tauri** (web UI + Rust core; WebView2 on Windows). Reason: 21st/Refero design fidelity 1:1, native Rust for search/AI/updates.
- AI backends v1: **OpenAI-compatible endpoints + local Ollama**; keys entered in settings.
- Voice: **out of v1** — mic button + trait seam only, no STT implementation.
- File search: **Windows Search API** (OS index), same behavior as stock Windows search.
