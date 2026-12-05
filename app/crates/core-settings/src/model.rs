//! `Settings` v1 — one section per architecture.md §3.6. Every field has a
//! serde default so partial/older files still load.

use core_ai::ProviderConfig;
use serde::{Deserialize, Serialize};

pub const SETTINGS_DIR_NAME: &str = "win11-taskbar-redesign";
pub const SETTINGS_FILE_NAME: &str = "settings.json";
pub const SETTINGS_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarPosition {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarAlignment {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeSettings {
    /// Chrome Bloom variant id (stage 02 concept names).
    pub variant: String,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            variant: "chrome-bloom".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BarSettings {
    pub position: BarPosition,
    pub alignment: BarAlignment,
    /// UI scale multiplier for the bar surface.
    pub scale: f32,
    pub auto_hide: bool,
}

impl Default for BarSettings {
    fn default() -> Self {
        Self {
            position: BarPosition::default(),
            alignment: BarAlignment::default(),
            scale: 1.0,
            auto_hide: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrayMode {
    /// Tray mirror off (v1 default — feature-flagged, architecture.md §3.7).
    #[default]
    Hidden,
    /// Best-effort legacy notification-area bridge.
    BestEffort,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TraySettings {
    pub mode: TrayMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Apps,
    Files,
    Calc,
    Ai,
    Web,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchSettings {
    pub sources: Vec<SourceKind>,
    /// Web suggestions are compiled in but OFF unless the user opts in (F3).
    pub web_opt_in: bool,
}

impl Default for SearchSettings {
    fn default() -> Self {
        Self {
            sources: vec![
                SourceKind::Apps,
                SourceKind::Files,
                SourceKind::Calc,
                SourceKind::Ai,
            ],
            web_opt_in: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    pub providers: Vec<ProviderConfig>,
    pub active: Option<String>,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            providers: core_ai::registry::Registry::with_defaults().providers,
            active: Some("stub".into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatesSettings {
    /// Manual by default; an opt-in daily background check (F6, §3.5.7).
    pub auto_check: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeySettings {
    pub search: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            search: "Alt+S".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pin {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub version: u32,
    pub theme: ThemeSettings,
    pub bar: BarSettings,
    pub tray: TraySettings,
    pub search: SearchSettings,
    pub ai: AiSettings,
    pub updates: UpdatesSettings,
    pub hotkeys: HotkeySettings,
    /// Pinned apps shown as tiles on the bar (F1).
    pub pins: Vec<Pin>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            theme: ThemeSettings::default(),
            bar: BarSettings::default(),
            tray: TraySettings::default(),
            search: SearchSettings::default(),
            ai: AiSettings::default(),
            updates: UpdatesSettings::default(),
            hotkeys: HotkeySettings::default(),
            pins: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_locked_values() {
        let s = Settings::default();
        assert_eq!(s.version, 1);
        assert_eq!(s.theme.variant, "chrome-bloom");
        assert_eq!(s.bar.position, BarPosition::Bottom);
        assert_eq!(s.bar.alignment, BarAlignment::Center);
        assert!(!s.search.web_opt_in);
        assert!(!s.updates.auto_check);
        assert_eq!(s.hotkeys.search, "Alt+S");
    }

    #[test]
    fn json_roundtrip() {
        let s = Settings::default();
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn partial_file_fills_defaults() {
        let back: Settings = serde_json::from_str(r#"{"bar": {"position": "top"}}"#).unwrap();
        assert_eq!(back.bar.position, BarPosition::Top);
        assert_eq!(back.bar.scale, 1.0);
        assert_eq!(back.theme.variant, "chrome-bloom");
        assert_eq!(back.hotkeys.search, "Alt+S");
    }
}
