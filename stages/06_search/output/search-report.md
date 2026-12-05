# Stage 06 — Search report

## What shipped

**Live file search (Windows Search index).** `crates/core-search/src/files.rs`
now runs the documented COM chain on Windows: `CoInitializeEx` →
`CSearchManager` (LOCAL_SERVER) → `GetCatalog("SystemIndex")` →
`GetQueryHelper` → `SetQuerySelectColumns("System.FileName,
System.ItemPathDisplay")` + `SetQueryMaxResults` + `SetQuerySyntax(NQS)` →
`GenerateSQLFromUserQuery` (single quotes escaped) → `Search.CollatorDSO.1`
OLE DB provider (`IDBProperties` init + 1 s timeout) → `ICommandText::Execute`
→ `IAccessor::CreateAccessor` (2 × `DBTYPE_WSTR`) → batched
`GetNextRows/GetData/ReleaseRows`. A 120 ms `Instant` budget aborts
enumeration and returns partial results; every failure path (CoInit denied,
class unregistered, COM/OLE DB error) degrades to an empty list, never a
panic (F3 requirement: the panel always opens).

Route note: the scaffold's `IID_ISearchQueryHelper` constant was wrong (not in
the SDK); corrected to `AB310581-AC80-11D1-8DF3-00C04FB6EF63` and
debug-asserted against the crate's projected IID. The MSDN task names differ
from the real `put_/get_`-style surface; the live call graph follows the
WSOleDB sample.

**Apps source.** `.desktop` parsing (Linux) and Start-Menu `.lnk` walk
(`ProgramData` + `APPDATA`, env-driven, unit-checked on Linux) — as scaffolded
in stage 04; unchanged this stage. UWP (`IAppListEntries`) enumeration
remains a named follow-up (needs `windows.data.foundation.collections`
projections and can't be validated off-Windows).

**Ranking + history.** Frequency/recency DB (`redb`) now persisted:
`FrequencyDb::create(<settings-dir>/frequency.redb)` is wired in the shell and
`SearchService::record_launch(path, now_ms)` is called on every
`open_result`/`launch_app` (F3 boost-by-usage).

**Panel UX (`ui/search.js`).** 120 ms debounce → `search_query`; Apps/Files/
Other sections in Chrome Bloom dark-slab styling; full keyboard navigation
(↑/↓ wrap, Enter open, Ctrl+Enter admin, Esc close); AI band reveal on typing
(stage 07); mic button present but disabled with the F5 scope tooltip.

## Verification

| Gate | Result |
|---|---|
| fmt / clippy `-D warnings` (linux + windows-gnu) | pass |
| `cargo test -p core-search` (33: +quote-escape, subtitle derivation, client filter, budget short-circuit, degrade-to-empty) | pass |
| mingw cross-check of the COM module (typechecks every `cfg(windows)` call) | pass |
| CI `ci.yml` core job (push) | success |

## Known gaps / owner-side items

- Live COM execution on a real machine (index on/off, OneDrive scopes) is
  owner-runtime: logic is typechecked + budget-guarded + fail-closed.
- Hotkey Alt+S opens the panel via `tauri-plugin-global-shortcut`, registered
  from `Settings.hotkeys.search`; registration failure is logged, not fatal.
- UWP app enumeration deferred (documented above).
