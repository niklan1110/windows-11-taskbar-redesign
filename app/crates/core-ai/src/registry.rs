//! Provider registry: the serde-persisted list behind settings "AI"
//! ("assistant of the user's choice", F4) and the factory that turns a
//! config row into a live [`ChatProvider`].

use serde::{Deserialize, Serialize};

use crate::keys::KeyStore;
use crate::provider::{ChatProvider, Ollama, OpenAiCompat, StubProvider};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    OpenAiCompat,
    Ollama,
    Stub,
}

/// One registry row; lives inside `settings.json` under `ai.providers`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub id: String,
    pub kind: ProviderKind,
    pub name: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool {
    true
}

/// The registry as persisted in settings (`ai.providers`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Registry {
    #[serde(default)]
    pub providers: Vec<ProviderConfig>,
}

impl Registry {
    /// A usable starting point: local Ollama plus the offline stub.
    pub fn with_defaults() -> Self {
        Self {
            providers: vec![
                ProviderConfig {
                    id: "ollama-local".into(),
                    kind: ProviderKind::Ollama,
                    name: "Ollama (local)".into(),
                    base_url: "http://localhost:11434".into(),
                    model: "llama3.1".into(),
                    enabled: true,
                },
                ProviderConfig {
                    id: "stub".into(),
                    kind: ProviderKind::Stub,
                    name: "Offline demo".into(),
                    base_url: String::new(),
                    model: "stub".into(),
                    enabled: true,
                },
            ],
        }
    }

    pub fn get(&self, id: &str) -> Option<&ProviderConfig> {
        self.providers.iter().find(|p| p.id == id)
    }

    /// The active pick, falling back to the first enabled row.
    pub fn active(&self, active_id: Option<&str>) -> Option<&ProviderConfig> {
        active_id
            .and_then(|id| self.get(id))
            .or_else(|| self.providers.iter().find(|p| p.enabled))
    }

    pub fn upsert(&mut self, cfg: ProviderConfig) {
        match self.providers.iter_mut().find(|p| p.id == cfg.id) {
            Some(slot) => *slot = cfg,
            None => self.providers.push(cfg),
        }
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.providers.len();
        self.providers.retain(|p| p.id != id);
        self.providers.len() != before
    }
}

/// Build a live provider from a registry row, pulling any API key from the
/// key store (never from settings JSON).
pub fn build_provider(cfg: &ProviderConfig, keys: &dyn KeyStore) -> Box<dyn ChatProvider> {
    match cfg.kind {
        ProviderKind::OpenAiCompat => Box::new(OpenAiCompat {
            base_url: cfg.base_url.clone(),
            api_key: keys.get(&cfg.id),
            model: cfg.model.clone(),
        }),
        ProviderKind::Ollama => Box::new(Ollama {
            base_url: if cfg.base_url.is_empty() {
                "http://localhost:11434".into()
            } else {
                cfg.base_url.clone()
            },
            model: cfg.model.clone(),
        }),
        ProviderKind::Stub => Box::new(StubProvider),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::InMemoryKeyStore;

    #[test]
    fn serde_roundtrip() {
        let reg = Registry::with_defaults();
        let json = serde_json::to_string(&reg).unwrap();
        let back: Registry = serde_json::from_str(&json).unwrap();
        assert_eq!(reg, back);
    }

    #[test]
    fn upsert_and_remove() {
        let mut reg = Registry::default();
        reg.upsert(ProviderConfig {
            id: "a".into(),
            kind: ProviderKind::Ollama,
            name: "A".into(),
            base_url: String::new(),
            model: "m".into(),
            enabled: true,
        });
        reg.upsert(ProviderConfig {
            id: "a".into(),
            kind: ProviderKind::Ollama,
            name: "A renamed".into(),
            base_url: String::new(),
            model: "m2".into(),
            enabled: false,
        });
        assert_eq!(reg.providers.len(), 1);
        assert_eq!(reg.get("a").unwrap().name, "A renamed");
        assert!(reg.remove("a"));
        assert!(!reg.remove("a"));
    }

    #[test]
    fn active_falls_back_to_first_enabled() {
        let reg = Registry::with_defaults();
        assert_eq!(reg.active(Some("stub")).unwrap().id, "stub");
        assert_eq!(reg.active(Some("nope")).unwrap().id, "ollama-local");
        assert_eq!(reg.active(None).unwrap().id, "ollama-local");
    }

    #[test]
    fn build_provider_uses_key_store_for_openai() {
        let keys = InMemoryKeyStore::default();
        keys.set("gpt", "sk-abc").unwrap();
        let cfg = ProviderConfig {
            id: "gpt".into(),
            kind: ProviderKind::OpenAiCompat,
            name: "GPT".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini".into(),
            enabled: true,
        };
        let p = build_provider(&cfg, &keys);
        assert_eq!(p.name(), "openai-compat");
        let stub = build_provider(
            &ProviderConfig {
                id: "s".into(),
                kind: ProviderKind::Stub,
                name: "s".into(),
                base_url: String::new(),
                model: String::new(),
                enabled: true,
            },
            &keys,
        );
        assert_eq!(stub.name(), "stub");
    }
}
