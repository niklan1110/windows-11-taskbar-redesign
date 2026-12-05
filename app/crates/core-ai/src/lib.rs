//! AI assistant seam (architecture.md §3.3).
//!
//! `ChatProvider` streams chunks into an mpsc sender; two real HTTP impls
//! (`OpenAiCompat`, `Ollama`) plus an offline `StubProvider`. SSE/NDJSON line
//! parsing is factored into pure functions in [`sse`] so it is unit-testable
//! without a server. API keys go through [`keys::KeyStore`], never settings
//! JSON, and are never logged.

pub mod grounding;
pub mod keys;
pub mod provider;
pub mod registry;
pub mod sse;

pub use keys::{InMemoryKeyStore, KeyStore};
pub use provider::{
    AiError, AiResult, ChatChunk, ChatMessage, ChatProvider, ChatRequest, Ollama, OpenAiCompat,
    StubProvider,
};
pub use registry::{build_provider, ProviderConfig, ProviderKind, Registry};
