//! File search source (§3.2): the OS Windows Search index via COM on
//! Windows; an empty fallback elsewhere.
//!
//! Windows route (stage 06, architecture.md §3.2): the MSDN-documented
//! `ISearchQueryHelper` + OLE DB path — `CSearchManager` → `SystemIndex`
//! catalog → `ISearchQueryHelper` → `GenerateSQLFromUserQuery` + `ConnectionString`
//! → `Search.CollatorDSO.1` provider → `ICommandText::Execute` → `IRowset`
//! reads of two `DBTYPE_WSTR` columns, all inside the 120 ms budget; any
//! failure degrades to an empty result.

use crate::rank::fuzzy_score;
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

/// SQL-ish quote escaping: single quotes are doubled so user-supplied
/// quote characters reach the generated Windows Search SQL as data, never
/// as syntax. Pure; used by the Windows path, tested on every platform.
pub fn escape_sql_quotes(query: &str) -> String {
    query.replace('\'', "''")
}

/// Subtitle for a file hit: its parent directory (the path up to the last
/// `\` or `/`, with trailing separators trimmed). `""` when the path has
/// no directory part.
pub fn parent_dir_display(path: &str) -> String {
    match path.rfind(['\\', '/']) {
        Some(i) => path[..i].trim_end_matches(['\\', '/']).to_string(),
        None => String::new(),
    }
}

/// Fallback title when the index returns a NULL `System.FileName`: the
/// last path segment.
pub fn file_name_display(path: &str) -> String {
    match path.rfind(['\\', '/']) {
        Some(i) => path[i + 1..].to_string(),
        None => path.to_string(),
    }
}

/// Client-side post-filter: keep a row only when the query fuzzy-matches
/// the file name or the full path. The index also returns content matches
/// whose name and path carry no trace of the query; `rank()` would drop
/// those downstream anyway, so rejecting them here saves work inside the
/// 120 ms budget.
pub fn keeps_row(query: &str, title: &str, path: &str) -> bool {
    fuzzy_score(query, title).is_some() || fuzzy_score(query, path).is_some()
}

/// Windows path: live Windows Search query (§3.2) over COM. Every failure
/// path — CoInit denied, class not registered, COM/OLE DB error, budget
/// overrun — degrades to an empty/partial `Vec`, never a panic.
#[cfg(target_os = "windows")]
#[allow(clippy::unusual_byte_groupings)] // GUID literals keep their 8-4-4-4-12 shape.
mod platform {
    use super::{escape_sql_quotes, file_name_display, keeps_row, parent_dir_display, FileSearch};
    use crate::types::{ItemKind, SearchItem};
    use std::ffi::c_void;
    use std::mem::{offset_of, size_of, ManuallyDrop};
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};
    use windows::core::{Interface, GUID, PCWSTR, PWSTR, VARIANT};
    use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
    use windows::Win32::System::Com::{
        CLSIDFromProgID, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
        CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::System::Search::{
        CSearchManager, IAccessor, ICommandText, IDBCreateCommand, IDBCreateSession, IDBInitialize,
        IDBProperties, IRowset, ISearchManager, ISearchQueryHelper, DBBINDING,
        DBCOLUMNFLAGS_ISNULLABLE, DBPROP, DBPROPSET, DBPROP_INIT_PROVIDERSTRING,
        DBPROP_INIT_TIMEOUT, DBTYPE_WSTR, HACCESSOR, SEARCH_NATURAL_QUERY_SYNTAX,
    };
    use windows::Win32::System::Variant::VariantClear;

    /// §3.2 budget: enumeration aborts once this elapses, returning what
    /// was read so far (timeout degradation — apps still return).
    const BUDGET: Duration = Duration::from_millis(120);

    /// `CLSID_CSearchQueryHelper` (Windows Search COM server). Kept as the
    /// documented seam constant; the live path walks the MSDN-documented
    /// `CSearchManager` → `GetCatalog` → `GetQueryHelper` chain instead.
    pub const CLSID_CSEARCHQUERYHELPER: GUID =
        GUID::from_u128(0x9e17_6b64_f548_4f51_b78e_6d3f17d79470);
    /// `IID_ISearchQueryHelper` (searchapi.h: AB310581-AC80-11D1-8DF3-00C04FB6EF63).
    /// Cross-checked against the `windows` crate's own `ISearchQueryHelper::IID`
    /// in `query_index_inner` (the earlier 9E176B6D comment on this seam was
    /// wrong — that value does not exist in the SDK).
    pub const IID_I_SEARCH_QUERY_HELPER: GUID =
        GUID::from_u128(0xab31_0581_ac80_11d1_8df3_00c04fb6ef63);
    /// `DBPROPSET_DBINIT` (oledb.h; the GUID constants of that header are not
    /// exported by windows 0.58, so declared from the header verbatim).
    const DBPROPSET_DBINIT: GUID = GUID::from_u128(0xc8b5_22bc_5cf3_11ce_ade5_00aa0044773d);
    /// `DBGUID_DEFAULT` SQL command dialect (oledb.h; likewise not exported).
    const DBGUID_DEFAULT: GUID = GUID::from_u128(0xc8b5_21fb_5cf3_11ce_ade5_00aa0044773d);
    /// `CLSID` of `Search.CollatorDSO.1` — the Microsoft OLE DB Provider for
    /// Search. Used as fallback when `CLSIDFromProgID` cannot resolve it.
    const CLSID_SEARCH_COLLATOR_DSO: GUID =
        GUID::from_u128(0x9e17_5b8b_f52a_11d8_b9a5_505054503030);
    /// `DBPROP_REQUIRED` (oledb.h `DBPROPOPTIONS`; constant not exported).
    const DBPROP_REQUIRED: u32 = 1;
    /// `DBSTATUS_S_OK` (rowset column status; constant not exported).
    const DBSTATUS_S_OK: u32 = 0;
    /// Seconds for `DBPROP_INIT_TIMEOUT` — bounds the provider connection.
    const INIT_TIMEOUT_SECONDS: i32 = 1;
    /// Rows pulled from `IRowset::GetNextRows` per batch.
    const ROW_BATCH: usize = 8;

    /// Null-terminated UTF-16 buffer for `PCWSTR` params (windows 0.58 has
    /// no `Param<PCWSTR> for &str`; that landed in 0.59).
    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// CoInitializeEx guard: apartment-threaded, tolerating
    /// `RPC_E_CHANGED_MODE` (somebody else already put this thread in the
    /// MTA — COM is still usable, we just must not uninitialize it).
    struct ComGuard(bool);

    impl ComGuard {
        fn init() -> Option<Self> {
            let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            if hr.is_err() && hr != RPC_E_CHANGED_MODE {
                return None;
            }
            // S_FALSE (already initialized on this thread) counts as ours too:
            // it bumped the refcount, so we own the matching CoUninitialize.
            Some(Self(hr != RPC_E_CHANGED_MODE))
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    /// Row layout bound via `IAccessor::CreateAccessor`: two nullable
    /// `DBTYPE_WSTR` columns (System.FileName, System.ItemPathDisplay).
    #[repr(C)]
    struct Row {
        name: *mut u16,
        name_len: usize,
        name_status: u32,
        path: *mut u16,
        path_len: usize,
        path_status: u32,
    }

    fn wstr_binding(
        ordinal: usize,
        ob_value: usize,
        ob_length: usize,
        ob_status: usize,
    ) -> DBBINDING {
        DBBINDING {
            iOrdinal: ordinal,
            obValue: ob_value,
            obLength: ob_length,
            obStatus: ob_status,
            wType: DBTYPE_WSTR.0 as u16,
            dwFlags: DBCOLUMNFLAGS_ISNULLABLE.0 as u32,
            ..Default::default()
        }
    }

    /// # Safety
    /// `p` must be a CoTaskMem-allocated, NUL-terminated string or null.
    unsafe fn pwstr_to_string(p: PWSTR) -> Option<String> {
        if p.is_null() {
            None
        } else {
            p.to_string().ok()
        }
    }

    /// # Safety
    /// `p` must be an NUL-UTF-16 string of at least one char or null.
    unsafe fn nullable_wstr(p: *mut u16, status: u32) -> Option<String> {
        if status != DBSTATUS_S_OK || p.is_null() {
            return None;
        }
        pwstr_to_string(PWSTR(p))
    }

    pub fn query_index(src: &FileSearch, query: &str, max: usize) -> Vec<SearchItem> {
        let query = query.trim();
        // TopHits honors both the caller's cap and the source's locked
        // max_results (25, §3.2).
        let max = max.min(src.max_results);
        if query.is_empty() || max == 0 {
            return Vec::new();
        }
        let _com = match ComGuard::init() {
            Some(g) => g,
            None => return Vec::new(),
        };
        let deadline = Instant::now() + BUDGET;
        unsafe { query_index_inner(query, max, deadline) }.unwrap_or_default()
    }

    /// The whole COM dance in one function so any `Err`/failure unwinds
    /// through `Option` and degrades to empty (caller turns `None` into
    /// `Vec::new()`).
    ///
    /// # Safety
    /// COM must be initialized on this thread (guaranteed by `ComGuard`).
    unsafe fn query_index_inner(
        query: &str,
        max: usize,
        deadline: Instant,
    ) -> Option<Vec<SearchItem>> {
        debug_assert_ne!(CLSID_CSEARCHQUERYHELPER, GUID::default());
        debug_assert_eq!(ISearchQueryHelper::IID, IID_I_SEARCH_QUERY_HELPER);

        // 1. Helper chain per MSDN "Querying the index with
        //    ISearchQueryHelper": CSearchManager → SystemIndex → helper.
        let manager: ISearchManager =
            CoCreateInstance(&CSearchManager, None, CLSCTX_LOCAL_SERVER).ok()?;
        let catalog_name = to_wide("SystemIndex");
        let catalog = manager.GetCatalog(PCWSTR(catalog_name.as_ptr())).ok()?;
        let helper = catalog.GetQueryHelper().ok()?;

        // 2. Query shape: two WSTR columns, TopHits = max, NQS syntax
        //    (designed for raw user text).
        let columns = to_wide("System.FileName, System.ItemPathDisplay");
        helper
            .SetQuerySelectColumns(PCWSTR(columns.as_ptr()))
            .ok()?;
        helper
            .SetQueryMaxResults(max.min(i32::MAX as usize) as i32)
            .ok()?;
        helper.SetQuerySyntax(SEARCH_NATURAL_QUERY_SYNTAX).ok()?;

        // 3. Compile the user query to Windows Search SQL. Quotes are
        //    doubled first so user quote characters survive as data.
        let escaped = to_wide(&escape_sql_quotes(query));
        let sql_raw = helper
            .GenerateSQLFromUserQuery(PCWSTR(escaped.as_ptr()))
            .ok()?;
        let sql_str = pwstr_to_string(sql_raw)?;
        CoTaskMemFree(Some(sql_raw.0 as *const c_void));
        let conn_raw = helper.ConnectionString().ok()?;
        let conn_str = pwstr_to_string(conn_raw)?;
        CoTaskMemFree(Some(conn_raw.0 as *const c_void));
        let sql = to_wide(&sql_str);

        // 4. Activate the Search OLE DB provider. The WSOleDB sample
        //    resolves "Search.CollatorDSO.1" by ProgID; the literal CLSID
        //    is the fallback.
        let progid = to_wide("Search.CollatorDSO.1");
        let clsid = CLSIDFromProgID(PCWSTR(progid.as_ptr())).unwrap_or(CLSID_SEARCH_COLLATOR_DSO);
        let dbi: IDBInitialize = CoCreateInstance(&clsid, None, CLSCTX_INPROC_SERVER).ok()?;

        // 5. Best-effort init properties: connection string from the query
        //    helper plus a 1 s connect timeout. The provider initializes
        //    without any properties at all (per WSOleDB), so failures here
        //    are ignored — only Initialize below is mandatory.
        if let Ok(props) = dbi.cast::<IDBProperties>() {
            let mut entries = [
                DBPROP {
                    dwPropertyID: DBPROP_INIT_PROVIDERSTRING.0 as u32,
                    dwOptions: DBPROP_REQUIRED,
                    ..Default::default()
                },
                DBPROP {
                    dwPropertyID: DBPROP_INIT_TIMEOUT.0 as u32,
                    dwOptions: DBPROP_REQUIRED,
                    ..Default::default()
                },
            ];
            entries[0].vValue = ManuallyDrop::new(VARIANT::from(conn_str.as_str()));
            entries[1].vValue = ManuallyDrop::new(VARIANT::from(INIT_TIMEOUT_SECONDS));
            let mut set = DBPROPSET {
                rgProperties: entries.as_mut_ptr(),
                cProperties: entries.len() as u32,
                guidPropertySet: DBPROPSET_DBINIT,
            };
            let _ = props.SetProperties(Some(std::slice::from_mut(&mut set)));
            for entry in entries.iter_mut() {
                let _ = VariantClear(&mut *entry.vValue);
            }
        }
        dbi.Initialize().ok()?;

        // 6. Session → command → SQL text → rowset.
        let session: IDBCreateCommand = dbi
            .cast::<IDBCreateSession>()
            .ok()?
            .CreateSession(None, &IDBCreateCommand::IID)
            .ok()?
            .cast()
            .ok()?;
        let cmd: ICommandText = session
            .CreateCommand(None, &ICommandText::IID)
            .ok()?
            .cast()
            .ok()?;
        cmd.SetCommandText(&DBGUID_DEFAULT, PCWSTR(sql.as_ptr()))
            .ok()?;

        let mut rowset_unk: Option<windows::core::IUnknown> = None;
        cmd.Execute(None, &IRowset::IID, None, None, Some(&mut rowset_unk))
            .ok()?;
        let rowset: IRowset = rowset_unk?.cast().ok()?;

        // 7. Accessor over the two DBTYPE_WSTR columns.
        let accessor = rowset.cast::<IAccessor>().ok()?;
        let bindings = [
            wstr_binding(
                1,
                offset_of!(Row, name),
                offset_of!(Row, name_len),
                offset_of!(Row, name_status),
            ),
            wstr_binding(
                2,
                offset_of!(Row, path),
                offset_of!(Row, path_len),
                offset_of!(Row, path_status),
            ),
        ];
        let mut haccessor = HACCESSOR(0);
        accessor
            .CreateAccessor(
                0,
                bindings.len(),
                bindings.as_ptr(),
                size_of::<Row>(),
                &mut haccessor,
                None,
            )
            .ok()?;

        // 8. Enumerate rows until max or the 120 ms deadline.
        let mut items: Vec<SearchItem> = Vec::new();
        while items.len() < max && Instant::now() < deadline {
            let want = (max - items.len()).min(ROW_BATCH);
            let mut handles: Vec<*mut usize> = vec![null_mut(); want];
            let mut got = 0usize;
            if rowset
                .GetNextRows(0, 0, &mut got, handles.as_mut_slice())
                .is_err()
            {
                break;
            }
            if got == 0 {
                break;
            }
            for &hrow in &handles[..got] {
                let mut row = Row {
                    name: null_mut(),
                    name_len: 0,
                    name_status: 1,
                    path: null_mut(),
                    path_len: 0,
                    path_status: 1,
                };
                if rowset
                    .GetData(
                        hrow as usize,
                        haccessor,
                        &mut row as *mut Row as *mut c_void,
                    )
                    .is_err()
                {
                    continue;
                }
                let Some(path) = nullable_wstr(row.path, row.path_status) else {
                    continue;
                };
                let title = nullable_wstr(row.name, row.name_status)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| file_name_display(&path));
                if !keeps_row(query, &title, &path) {
                    continue;
                }
                items.push(
                    SearchItem::new(ItemKind::File, title, parent_dir_display(&path))
                        .with_path(path),
                );
                if items.len() >= max || Instant::now() >= deadline {
                    break;
                }
            }
            // The HROW array is CoTaskMem-allocated by the provider.
            let _ = rowset.ReleaseRows(
                got,
                handles.as_ptr() as *const usize,
                null(),
                null_mut(),
                null_mut(),
            );
            CoTaskMemFree(Some(handles.as_ptr() as *const c_void));
            if got < want {
                break; // end of rowset
            }
        }
        let _ = accessor.ReleaseAccessor(haccessor, None);
        Some(items)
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
            // Live COM on Windows: results depend on the machine's index,
            // so the contract here is only "never panics, returns a Vec".
            let _ = items;
        } else {
            assert!(items.is_empty());
        }
    }

    #[test]
    fn empty_query_and_zero_max_short_circuit() {
        let src = FileSearch::new();
        assert!(src.search("   ", 25).is_empty());
        assert!(src.search("report", 0).is_empty());
    }

    #[test]
    fn sql_quotes_are_doubled() {
        assert_eq!(escape_sql_quotes("it's a plan"), "it''s a plan");
        assert_eq!(escape_sql_quotes("''"), "''''");
        assert_eq!(escape_sql_quotes("no quotes here"), "no quotes here");
    }

    #[test]
    fn parent_dir_subtitle_handles_both_separators() {
        assert_eq!(
            parent_dir_display("C:\\Users\\me\\Docs\\report.docx"),
            "C:\\Users\\me\\Docs"
        );
        assert_eq!(parent_dir_display("/home/me/report.txt"), "/home/me");
        assert_eq!(parent_dir_display("C:\\a.txt"), "C:");
        assert_eq!(parent_dir_display("report.txt"), "");
        assert_eq!(parent_dir_display("/"), "");
    }

    #[test]
    fn file_name_fallback_takes_last_segment() {
        assert_eq!(file_name_display("C:\\a\\b.pdf"), "b.pdf");
        assert_eq!(file_name_display("b.pdf"), "b.pdf");
    }

    #[test]
    fn client_filter_keeps_name_or_path_matches() {
        assert!(keeps_row(
            "report",
            "report-2024.docx",
            "C:\\me\\report-2024.docx"
        ));
        // name misses, path carries the query → kept
        assert!(keeps_row("budget", "Q3.xlsx", "C:\\budgets\\Q3.xlsx"));
        // neither carries it → dropped (rank() would discard it anyway)
        assert!(!keeps_row("zzqqxx", "report.docx", "C:\\me\\report.docx"));
    }
}
