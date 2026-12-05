//! The fan-out service (§3.2): keystroke → sources → merge → ranked list.
//! Calculator/units short-circuit; the AI band item is always offered; the
//! web source only runs when `web_opt_in` is set (F3, default OFF).

use crate::app_index::AppIndex;
use crate::calc;
use crate::files::FileSearch;
use crate::rank::{rank, FrequencyDb};
use crate::types::{ItemKind, SearchItem, SearchSource};
use crate::units;
use crate::web::WebSearchSource;

/// Per-call context; `now_ms` is injected so recency is deterministic.
#[derive(Debug, Clone, Copy)]
pub struct QueryCtx {
    pub now_ms: i64,
    pub web_opt_in: bool,
    pub max_results: usize,
}

impl Default for QueryCtx {
    fn default() -> Self {
        Self {
            now_ms: 0,
            web_opt_in: false,
            max_results: 25,
        }
    }
}

pub struct SearchService {
    pub apps: AppIndex,
    pub files: FileSearch,
    pub web: WebSearchSource,
    pub freq: Option<FrequencyDb>,
}

impl SearchService {
    pub fn new() -> Self {
        Self {
            apps: AppIndex::new(),
            files: FileSearch::new(),
            web: WebSearchSource,
            freq: None,
        }
    }

    pub fn with_freq(mut self, freq: FrequencyDb) -> Self {
        self.freq = Some(freq);
        self
    }

    /// Note that the user launched `path`, so ranking favours it next time
    /// (F3 recency/frequency boost). Best-effort: no DB → no-op.
    pub fn record_launch(&self, path: &str, now_ms: i64) {
        if let Some(freq) = &self.freq {
            let _ = freq.record_hit(path, now_ms);
        }
    }

    /// One search round: pinned calc/units items first, then ranked
    /// apps+files, then the AI band, then (opt-in) web suggestions.
    pub fn search(&self, query: &str, ctx: &QueryCtx) -> Vec<SearchItem> {
        let query = query.trim();
        if query.is_empty() {
            return Vec::new();
        }

        let mut pinned: Vec<SearchItem> = Vec::new();
        if let Ok(value) = calc::eval(query) {
            pinned.push(
                SearchItem::new(ItemKind::Calc, format!("{query} = {value}"), "calculator")
                    .with_score(100.0),
            );
        } else if let Some(Ok(value)) = units::eval_expression(query) {
            pinned.push(
                SearchItem::new(
                    ItemKind::Calc,
                    format!("{query} = {value}"),
                    "unit conversion",
                )
                .with_score(100.0),
            );
        }

        let mut candidates = self.apps.search(query, ctx.max_results);
        candidates.extend(self.files.search(query, ctx.max_results));
        let mut results = rank(query, candidates, self.freq.as_ref(), ctx.now_ms);
        results.splice(0..0, pinned);

        results.push(
            SearchItem::new(
                ItemKind::Ai,
                format!("Ask AI: {query}"),
                "answer from your provider, with citations",
            )
            .with_score(5.0),
        );

        if ctx.web_opt_in {
            results.extend(self.web.search(query, 1));
        }
        results.truncate(ctx.max_results.max(1));
        results
    }
}

impl Default for SearchService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(items: &[SearchItem]) -> Vec<ItemKind> {
        items.iter().map(|i| i.kind).collect()
    }

    #[test]
    fn calculator_query_short_circuits_at_top() {
        let svc = SearchService::new();
        let out = svc.search(
            "3*(4+2)^2",
            &QueryCtx {
                now_ms: 0,
                web_opt_in: false,
                max_results: 25,
            },
        );
        assert_eq!(out[0].kind, ItemKind::Calc);
        assert!(out[0].title.contains("108"));
    }

    #[test]
    fn unit_conversion_produces_calc_item() {
        let svc = SearchService::new();
        let out = svc.search("10 km to mi", &QueryCtx::default());
        assert_eq!(out[0].kind, ItemKind::Calc);
        assert!(out[0].title.contains("6.2137"));
    }

    #[test]
    fn ai_band_item_always_appended() {
        let svc = SearchService::new();
        let out = svc.search("anything", &QueryCtx::default());
        assert!(kinds(&out).contains(&ItemKind::Ai));
    }

    #[test]
    fn web_items_gated_off_by_default() {
        let svc = SearchService::new();
        let out = svc.search("report", &QueryCtx::default());
        assert!(
            !kinds(&out).contains(&ItemKind::Web),
            "web source must be off unless web_opt_in"
        );
        let out = svc.search(
            "report",
            &QueryCtx {
                now_ms: 0,
                web_opt_in: true,
                max_results: 25,
            },
        );
        assert!(kinds(&out).contains(&ItemKind::Web));
    }

    #[test]
    fn empty_query_returns_nothing() {
        let svc = SearchService::new();
        assert!(svc.search("   ", &QueryCtx::default()).is_empty());
    }
}
