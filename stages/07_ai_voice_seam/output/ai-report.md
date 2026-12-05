# Stage 07 — AI + voice seam report

## What shipped

**Provider registry (F4).** CRUD for providers lives in Settings
(`ui/settings.js`): name, kind (`openai` | `ollama`), `base_url`, `model`,
active radio, delete, add. `Registry`/`build_provider` in `core-ai` construct
`OpenAiCompat` or `Ollama` providers. API keys go to the **Windows Credential
Manager** via `WindowsCredentialKeyStore` (`set_provider_key` → keyring;
never in settings.json, never logged — F4). Non-Windows dev falls back to the
in-memory store.

**Streaming chat.** `ai_chat_start` resolves provider (explicit id → active →
default), streams chunks through an mpsc pump, emits `ai://chunk`
`{provider, text, done}` to the search window; `ui/search.js` renders streamed
markdown-ish text (bold/code/lists via `w11md`).

**Integrated search (F4 must).** Read-only grounding, implemented as a
pre-flight rather than model-tool-calling so *any* model works, including
tool-less Ollama models: `core_ai::grounding::grounded_prompt` runs
`SearchService` on the question, prepends the top 5 local paths with a
"cite paths inline" instruction; the panel turns paths mentioned in the answer
into citation chips that re-open the file (`open_result`). Unit-tested:
passthrough with no results, path list + question layout, cap at 5.

**Voice (F5 seam).** `core-voice::VoiceEngine` trait + `StubVoiceEngine`
always returning `Unavailable("voice is out of v1 scope")`; mic button in the
panel is disabled with that tooltip; `voice_start` command returns the scoped
error. Seam intact for a future whisper-on-device drop-in.

## Verification

| Gate | Result |
|---|---|
| fmt / clippy `-D warnings` (linux + windows-gnu) | pass |
| `cargo test -p core-ai` (16: SSE parsing, chunking, provider mocks, grounding×3) | pass |
| `cargo test -p core-voice` (stub always-unavailable) | pass |
| `ai://chunk` event contract with `ui/search.js` | verified in mock smoke test (5 chunks + done) |

## Known gaps / owner-side items

- The Ollama end-to-end demo (add provider → streamed answer → cited file)
  needs a machine with Ollama running — owner-runtime; provider/streaming
  logic is mock-tested, grounding is unit-tested.
- OpenAI-compatible key round-trip through Credential Manager is
  owner-runtime (keyring backend can't run on this Linux box; interface is
  trait-tested against `InMemoryKeyStore`).
