# 07_ai_voice_seam — providers, chat, search tool, voice stub

One job: deliver F4 (assistant of the user's choice) and the F5 voice seam.

## Inputs
- Working (this run): `../06_search/output/search-report.md`, `app/`
- Reference (every run): `../../_shared/constraints.md`, `../03_architecture/output/architecture.md` (§3.3, §3.4)

## Process
1. If `../06_search/output/check.md` is not `pass`, stop and say so.
2. `core-ai`: `ChatProvider` trait; `OpenAiCompat` and `Ollama` impls over `reqwest` SSE streaming; provider registry CRUD in settings; active-provider pick; keys via `keyring` (Windows Credential Manager), never logged.
3. Integrated search: read-only `local_search` tool offered to the model; answers render citation chips that open the file.
4. `core-voice`: `VoiceEngine` trait + `StubVoiceEngine` (`Unavailable("not in v1")`); mic button renders disabled state in the search panel (design element stays visible).
5. Chat surface inside the search panel AI band per Chrome Bloom.

## Outputs
- `app/` changes + `output/ai-report.md` (provider setup + demo walkthrough with Ollama local model)

## Check
fmt/clippy/build exit 0 + demo: add an Ollama provider in settings, ask a question, get streamed answer; ask a file question, get answer citing a real local file via the tool. Owner confirms; agent records `output/check.md`.
