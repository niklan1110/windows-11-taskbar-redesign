# Setup questionnaire — configure the factory once

Answers get written into `_shared/constraints.md` as reference files. Every future run reads them; no run should ever re-ask them.

Already answered by the owner on 2026-12-05 (see `_shared/constraints.md`): language (Rust), update path (GitHub Releases in settings), search scope (apps + files + AI + voice), design bar (4 distinct concepts with screenshots), gap research required.

Still open — answer these and the answers move into `_shared/constraints.md`:

1. **Integration model**: should the app fully replace the Windows taskbar (hook/kill Explorer's bar) or run as an always-on-top overlay bar the user styles? (affects risk, effort, and how "done" looks)
2. **AI assistants**: which providers must the first release support? (OpenAI, Anthropic, local Ollama, any OpenAI-compatible endpoint?) Are API keys entered in settings?
3. **Voice**: is voice in scope for v1 at all, and local (Whisper) or cloud STT?
4. **File search**: is searching OS-indexed locations via Windows Search acceptable, or must the app own its index (speed/privacy tradeoff)?
5. **Definition of done for v1**: what is the smallest taskbar you'd ship — which features are must-have vs. fast-follow? (becomes `_shared/definition-of-done.md`)
6. **Distribution**: GitHub Releases only, or also winget? Are signed installers required (SmartScreen)?
