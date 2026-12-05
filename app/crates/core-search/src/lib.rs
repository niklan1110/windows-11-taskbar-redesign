//! Search pipeline (architecture.md §3.2).
//!
//! Fan-out over [`sources`](SearchSource)s, unified [`SearchItem`] shape,
//! nucleo fuzzy ranking with recency/frequency boost from a redb table.
//! The web source is compiled but gated OFF behind `search.web_opt_in` (F3).
//! Calculator and unit conversion are hand-rolled (shunting-yard + a
//! table-driven unit table).

pub mod app_index;
pub mod calc;
pub mod files;
pub mod rank;
pub mod service;
pub mod types;
pub mod units;
pub mod web;

pub use app_index::{AppEntry, AppIndex};
pub use calc::{eval as calc_eval, CalcError};
pub use files::FileSearch;
pub use rank::{fuzzy_score, rank, FrequencyDb};
pub use service::SearchService;
pub use types::{ItemKind, SearchItem, SearchSource};
pub use units::{convert as unit_convert, eval_expression as unit_eval, UnitError};
pub use web::WebSearchSource;
