//! Ranking (§3.2): nucleo fuzzy match × recency × frequency, with the
//! frequency DB in a single-file embedded redb table.

use std::path::Path;

use nucleo_matcher::{
    pattern::{CaseMatching, Normalization, Pattern},
    Config, Matcher, Utf32Str,
};

use crate::types::{ItemKind, SearchItem};

/// Fuzzy match score of `query` inside `text` (nucleo, neovim's matcher).
/// `None` = no match.
pub fn fuzzy_score(query: &str, text: &str) -> Option<u32> {
    let mut matcher = Matcher::new(Config::DEFAULT);
    let mut buf_q = Vec::new();
    let mut buf_t = Vec::new();
    let needle = Utf32Str::new(query, &mut buf_q);
    let haystack = Utf32Str::new(text, &mut buf_t);
    matcher.fuzzy_match(haystack, needle).map(u32::from)
}

fn fuzzy_score_ci(query: &str, text: &str) -> Option<u32> {
    // Pattern applies smarter word-start/camel-case bonuses than raw fuzzy.
    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    let mut matcher = Matcher::new(Config::DEFAULT);
    let mut buf_t = Vec::new();
    let haystack = Utf32Str::new(text, &mut buf_t);
    pattern.score(haystack, &mut matcher)
}

/// Frequency + last-seen stats for one result key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitStats {
    pub count: u64,
    pub last_seen_ms: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum RankError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    // redb's error enums are wide; box them to keep Result small (clippy::result_large_err)
    #[error("redb database: {0}")]
    Database(Box<redb::DatabaseError>),
    #[error("redb transaction: {0}")]
    Transaction(Box<redb::TransactionError>),
    #[error("redb table: {0}")]
    Table(Box<redb::TableError>),
    #[error("redb storage: {0}")]
    Storage(Box<redb::StorageError>),
    #[error("redb commit: {0}")]
    Commit(Box<redb::CommitError>),
}

macro_rules! boxed_from {
    ($variant:ident, $ty:ty) => {
        impl From<$ty> for RankError {
            fn from(e: $ty) -> Self {
                RankError::$variant(Box::new(e))
            }
        }
    };
}

boxed_from!(Database, redb::DatabaseError);
boxed_from!(Transaction, redb::TransactionError);
boxed_from!(Table, redb::TableError);
boxed_from!(Storage, redb::StorageError);
boxed_from!(Commit, redb::CommitError);

const HITS: redb::TableDefinition<'static, String, String> = redb::TableDefinition::new("hits");

/// Single-file embedded KV of launch counts, stored under the settings dir
/// (architecture.md §3.2).
pub struct FrequencyDb {
    db: redb::Database,
}

impl FrequencyDb {
    /// Open (creating if needed) the DB at `path`; parent dir must exist.
    pub fn create(path: &Path) -> Result<Self, RankError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let db = redb::Database::create(path)?;
        // materialize the table so read-only opens never hit TableDoesNotExist
        let txn = db.begin_write()?;
        txn.open_table(HITS)?;
        txn.commit()?;
        Ok(Self { db })
    }

    /// Record a launch/selection of `key`.
    pub fn record_hit(&self, key: &str, now_ms: i64) -> Result<(), RankError> {
        let prev = self.stats(key)?.unwrap_or(HitStats {
            count: 0,
            last_seen_ms: 0,
        });
        let value = format!("{},{}", prev.count + 1, now_ms);
        let txn = self.db.begin_write()?;
        {
            let mut table = txn.open_table(HITS)?;
            table.insert(key.to_string(), value)?;
        }
        txn.commit()?;
        Ok(())
    }

    pub fn stats(&self, key: &str) -> Result<Option<HitStats>, RankError> {
        let txn = self.db.begin_read()?;
        let table = txn.open_table(HITS)?;
        let Some(guard) = table.get(key.to_string())? else {
            return Ok(None);
        };
        let raw = guard.value();
        let (count, last) = raw.split_once(',').unwrap_or(("0", "0"));
        Ok(Some(HitStats {
            count: count.parse().unwrap_or(0),
            last_seen_ms: last.parse().unwrap_or(0),
        }))
    }
}

/// Score contribution of usage history: log-scaled frequency plus a
/// stepped recency bonus.
fn usage_boost(stats: Option<HitStats>, now_ms: i64) -> f64 {
    let Some(stats) = stats else {
        return 0.0;
    };
    let mut boost = (stats.count as f64 + 1.0).ln() * 10.0;
    let age_ms = (now_ms - stats.last_seen_ms).max(0);
    const HOUR: i64 = 3_600_000;
    if age_ms <= HOUR {
        boost += 50.0;
    } else if age_ms <= 24 * HOUR {
        boost += 25.0;
    } else if age_ms <= 7 * 24 * HOUR {
        boost += 10.0;
    }
    boost
}

/// Re-score `items` (apps/files) against `query` and sort best-first.
/// Items the fuzzy matcher rejects are dropped. `now_ms` is injected so
/// recency is deterministic in tests.
pub fn rank(
    query: &str,
    items: Vec<SearchItem>,
    freq: Option<&FrequencyDb>,
    now_ms: i64,
) -> Vec<SearchItem> {
    let mut scored: Vec<SearchItem> = items
        .into_iter()
        .filter_map(|mut item| {
            let match_score = fuzzy_score_ci(query, &item.title).or_else(|| {
                let hay = format!("{} {}", item.title, item.subtitle);
                fuzzy_score_ci(query, &hay)
            })?;
            // Nucleo scores ~16/matched char with bonuses; cap into 0..=100.
            let base = (match_score as f64 / 16.0).min(100.0);
            let key = format!(
                "{:?}:{}",
                item.kind,
                item.path.as_deref().unwrap_or(&item.title)
            );
            let stats = freq.and_then(|f| f.stats(&key).ok().flatten());
            item.score = base + usage_boost(stats, now_ms);
            Some(item)
        })
        .collect();
    scored.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(kind_rank(a.kind).cmp(&kind_rank(b.kind)))
    });
    scored
}

fn kind_rank(kind: ItemKind) -> u8 {
    match kind {
        ItemKind::Calc => 0,
        ItemKind::App => 1,
        ItemKind::File => 2,
        ItemKind::Web => 3,
        ItemKind::Ai => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ItemKind;

    fn temp_db(tag: &str) -> (std::path::PathBuf, FrequencyDb) {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("w11tr-freq-{tag}-{}-{n}", std::process::id()));
        let path = dir.join("freq.redb");
        let db = FrequencyDb::create(&path).unwrap();
        (dir, db)
    }

    #[test]
    fn fuzzy_scores_match_and_rejects() {
        assert!(fuzzy_score("chrome", "Google Chrome").is_some());
        assert!(fuzzy_score("chr", "Google Chrome").is_some());
        assert!(fuzzy_score("zzz", "Google Chrome").is_none());
    }

    #[test]
    fn frequency_db_roundtrip_and_boost() {
        let (dir, db) = temp_db("roundtrip");
        assert_eq!(db.stats("chrome").unwrap(), None);
        db.record_hit("chrome", 1_000).unwrap();
        db.record_hit("chrome", 2_000).unwrap();
        assert_eq!(
            db.stats("chrome").unwrap(),
            Some(HitStats {
                count: 2,
                last_seen_ms: 2_000
            })
        );
        assert!(usage_boost(db.stats("chrome").unwrap(), 2_000 + 60_000) > usage_boost(None, 0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn recency_boost_decays_in_steps() {
        let now = 1_000_000_000_000i64;
        let stats = |age| {
            Some(HitStats {
                count: 1,
                last_seen_ms: now - age,
            })
        };
        let hour = 3_600_000;
        let fresh = usage_boost(stats(hour / 2), now);
        let today = usage_boost(stats(2 * hour), now);
        let week = usage_boost(stats(30 * hour), now);
        let stale = usage_boost(stats(30 * 24 * hour), now);
        assert!(fresh > today && today > week && week > stale);
        assert!((fresh - today - 25.0).abs() < 1e-9);
        assert!((today - week - 15.0).abs() < 1e-9);
    }

    #[test]
    fn ranking_orders_by_match_then_usage() {
        let (dir, db) = temp_db("order");
        let items = || {
            vec![
                SearchItem::new(ItemKind::App, "Calculator", "Utility").with_path("calc"),
                SearchItem::new(ItemKind::App, "Calc Tool", "Math").with_path("calc-tool"),
                SearchItem::new(ItemKind::App, "Music", "Player").with_path("music"),
            ]
        };
        let now = 1_000_000_000_000i64;
        let ranked = rank("calc", items(), None, now);
        assert_eq!(ranked[0].title, "Calculator");
        assert!(ranked.iter().any(|i| i.title == "Calc Tool"));
        assert!(
            ranked.iter().all(|i| i.title != "Music"),
            "non-match dropped"
        );

        // heavily-used "Calc Tool" outranks the better raw match
        for _ in 0..20 {
            db.record_hit("App:calc-tool", now - 60_000).unwrap();
        }
        let ranked = rank("calc", items(), Some(&db), now);
        assert_eq!(ranked[0].title, "Calc Tool");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
