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
- Rust UI framework (candidates to weigh in 03: Tauri, Slint, iced, egui, native WinUI interop).
- Taskbar integration model: full Explorer replacement vs. always-on-top overlay bar.
- AI assistant backends to support first (OpenAI / Anthropic / local Ollama / custom endpoint).
- Voice input engine (local Whisper vs. cloud STT).
- File search engine: own index vs. OS Windows Search API.
- Packaging/signing for releases.
