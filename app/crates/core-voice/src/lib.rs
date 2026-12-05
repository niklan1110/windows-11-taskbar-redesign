//! Voice seam (architecture.md §3.4).
//!
//! v1 ships the trait and the disabled mic button only — no STT backend.
//! The seam exists so a real engine (e.g. Whisper) drops in without touching
//! call sites.

use thiserror::Error;

/// Handle to a live capture+transcription session. Exists so the trait
/// signature is final; no backend produces one in v1.
#[derive(Debug)]
pub struct VoiceSession {
    _private: (),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VoiceError {
    #[error("voice unavailable: {0}")]
    Unavailable(String),
}

/// Backend for the search-panel mic button.
pub trait VoiceEngine: Send + Sync {
    /// Begin a dictation session, or explain why voice is not available.
    fn start(&self) -> Result<VoiceSession, VoiceError>;
}

/// The only engine shipped in v1: always reports voice as out of scope.
pub struct StubVoiceEngine;

impl VoiceEngine for StubVoiceEngine {
    fn start(&self) -> Result<VoiceSession, VoiceError> {
        Err(VoiceError::Unavailable(
            "voice is out of v1 scope".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_engine_is_explicitly_unavailable() {
        let err = StubVoiceEngine.start().unwrap_err();
        match &err {
            VoiceError::Unavailable(msg) => assert_eq!(msg, "voice is out of v1 scope"),
        }
        assert!(err.to_string().contains("out of v1 scope"));
    }

    #[test]
    fn trait_is_object_safe_and_shared() {
        let engine: Box<dyn VoiceEngine> = Box::new(StubVoiceEngine);
        assert!(engine.start().is_err());
    }
}
