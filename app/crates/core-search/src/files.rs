//! File search source (§3.2): the OS Windows Search index via COM
//! `CSearchQueryHelper` on Windows; an empty fallback elsewhere.

use crate::types::{SearchItem, SearchSource};

/// Locked decision: file search is the OS index (same behavior as stock
/// Windows search), not a custom index.
#[derive(Debug, Default)]
pub struct FileSearch {
    pub max_results: usize,
}

impl FileSearch {
    pub fn new() -> Self {
        Self { max_results: 25 }
    }
}

impl SearchSource for FileSearch {
    fn id(&self) -> &'static str {
        "files"
    }

    fn search(&self, query: &str, max: usize) -> Vec<SearchItem> {
        platform::query_index(self, query, max)
    }
}

/// Windows path: the COM CSearchQueryHelper declaration. The live COM call
/// (activate CLSID, set Query/TopHits/Limits, GetResults) runs the §3.2
/// SQL-ish query inside the 120 ms budget and lands in stage 06; the
/// identifiers are declared here so the seam is concrete.
#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use windows::core::GUID;

    /// `CLSID_CSearchQueryHelper` (Windows Search COM server).
    pub const CLSID_CSEARCHQUERYHELPER: GUID =
        GUID::from_u128(0x9e17_6b64_f548_4f51_b78e_6d3f17d79470);
    /// `IID_ISearchQueryHelper`.
    pub const IID_I_SEARCH_QUERY_HELPER: GUID =
        GUID::from_u128(0x9e17_6b6d_f548_4f51_b78e_6d3f17d79470);

    pub fn query_index(_src: &FileSearch, _query: &str, _max: usize) -> Vec<SearchItem> {
        // Stage 06: CoCreateInstance(CLSID_CSEARCHQUERYHELPER) →
        // ISearchQueryHelper { SetQuery, SetQueryProperties, SetTopHits,
        // SetLimits, GetResults } with timeout degradation. Returns empty in
        // the scaffold so the pipeline shape is exercised on Windows too.
        // (windows 0.58's GUID has no is_zero(); compare against the default
        // all-zero GUID instead.)
        debug_assert_ne!(CLSID_CSEARCHQUERYHELPER, GUID::default());
        debug_assert_ne!(IID_I_SEARCH_QUERY_HELPER, GUID::default());
        Vec::new()
    }
}

/// Non-Windows dev boxes have no OS index to query; the source degrades to
/// empty and the fan-out still returns apps/calc results.
#[cfg(not(target_os = "windows"))]
mod platform {
    use super::*;

    pub fn query_index(_src: &FileSearch, _query: &str, _max: usize) -> Vec<SearchItem> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_source_degrades_to_empty_off_windows() {
        let src = FileSearch::new();
        assert_eq!(src.id(), "files");
        let items = src.search("report", 25);
        if cfg!(windows) {
            // scaffold: even on Windows the COM call is not live yet
            assert!(items.is_empty());
        } else {
            assert!(items.is_empty());
        }
    }
}
