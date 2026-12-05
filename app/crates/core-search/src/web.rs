//! Web suggestion source: compiled in but gated OFF unless the user opts in
//! (`search.web_opt_in`, F3). Produces a single local suggestion item — no
//! network call in the scaffold.

use crate::types::{ItemKind, SearchItem, SearchSource};

#[derive(Debug, Default)]
pub struct WebSearchSource;

impl SearchSource for WebSearchSource {
    fn id(&self) -> &'static str {
        "web"
    }

    fn search(&self, query: &str, _max: usize) -> Vec<SearchItem> {
        vec![SearchItem::new(
            ItemKind::Web,
            format!("Search the web for “{query}”"),
            "web · opens in your browser",
        )
        .with_score(30.0)]
    }
}
