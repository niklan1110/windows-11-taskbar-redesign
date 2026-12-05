//! Unified result shape and the source contract (§3.2).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    App,
    File,
    Web,
    Calc,
    Ai,
}

/// One ranked result. `score` is filled in by [`crate::rank`] (pinned items
/// such as calculator results carry a fixed score).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchItem {
    pub kind: ItemKind,
    pub title: String,
    pub subtitle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub score: f64,
}

impl SearchItem {
    pub fn new(kind: ItemKind, title: impl Into<String>, subtitle: impl Into<String>) -> Self {
        Self {
            kind,
            title: title.into(),
            subtitle: subtitle.into(),
            path: None,
            score: 0.0,
        }
    }

    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn with_score(mut self, score: f64) -> Self {
        self.score = score;
        self
    }
}

/// One backend of the fan-out. Kept synchronous on purpose: every source
/// must answer inside the 120 ms budget (§3.2) or degrade.
pub trait SearchSource: Send + Sync {
    fn id(&self) -> &'static str;
    fn search(&self, query: &str, max: usize) -> Vec<SearchItem>;
}
