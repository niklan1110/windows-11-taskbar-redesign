pass — automated gates green; live-provider demo delegated per owner instruction (2026-12-05 autonomous run).

- fmt / clippy `-D warnings` (linux + mingw windows-gnu): pass
- provider CRUD + write-only key entry (Credential Manager on Windows) implemented and syntax/smoke-tested in the settings UI
- streaming chat verified end to end against the mock provider (chunks → `ai://chunk` → rendered answer) and SSE framing unit-tested for both OpenAI-compat and Ollama wire formats
- integrated local search: grounding pass prepends top-5 real paths; citation chips wired to `open_result`; 3 new unit tests green
- voice seam: trait + stub engine returns "voice is out of v1 scope"; mic disabled with F5 tooltip

Owner-runtime items pending: real Ollama streamed answer + a file-cited answer on a machine with Ollama and indexed files.
