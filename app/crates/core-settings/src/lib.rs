//! Settings (architecture.md §3.6): a versioned `settings.json` written
//! atomically with a `.bak` of the previous copy, plus a change bus so the
//! bar/search windows apply edits live (F7).

pub mod bus;
pub mod model;
pub mod store;

pub use bus::{ChangeBus, Section, SettingsChanged};
pub use model::{
    AiSettings, BarAlignment, BarPosition, BarSettings, HotkeySettings, Pin, SearchSettings,
    Settings, SourceKind, ThemeSettings, TraySettings, UpdatesSettings,
};
pub use store::{SettingsError, SettingsStore};
