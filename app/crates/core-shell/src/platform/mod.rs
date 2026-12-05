//! Platform seam: the small surface through which the bar talks to the OS
//! window manager (architecture.md §3.1).
//!
//! Everything OS-facing funnels through the free functions re-exported here
//! (`list_windows`, `focus_window`, …). The Windows implementation lives in
//! [`windows_impl`]; off-Windows the calls degrade to no-ops so the UI dev
//! loop runs on Linux. Pure rules (`should_show_in_bar`, `window_sort_key`)
//! are shared and unit-tested here.

use serde::{ser::Serializer, Serialize};

#[cfg(not(target_os = "windows"))]
mod stub;

#[cfg(target_os = "windows")]
mod windows_impl;

#[cfg(target_os = "windows")]
pub use windows_impl::{
    close_window, focus_window, icon_png, launch_app, list_windows, minimize_window, open_flyout,
    system_status,
};

#[cfg(not(target_os = "windows"))]
pub use stub::{
    close_window, focus_window, icon_png, launch_app, list_windows, minimize_window, open_flyout,
    system_status,
};

/// Title of our own bar windows — never listed in the bar itself.
pub const OWN_WINDOW_TITLE: &str = "Win11 Taskbar Redesign";

/// One top-level window as the bar sees it (a snapshot; the live model is
/// [`crate::TaskbarModel`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct WindowInfo {
    /// Native window handle, widened to u64 so it survives JSON.
    pub id: u64,
    pub title: String,
    pub process_id: u32,
    pub minimized: bool,
    pub focused: bool,
    /// Full exe path when the OS gives it to us; best-effort.
    pub exe_path: Option<String>,
}

/// Live battery state, mirrored from the OS power status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct BatteryInfo {
    pub has_battery: bool,
    pub percent: u8,
    pub charging: bool,
}

/// Live master-volume state of the default render endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct VolumeInfo {
    pub percent: u8,
    pub muted: bool,
}

/// Everything the tray cluster renders from live system state. Each probe
/// is best-effort: `None`/`false` means "could not be determined", never an
/// error the bar has to handle.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct SystemStatus {
    pub battery: Option<BatteryInfo>,
    pub network_connected: bool,
    pub volume: Option<VolumeInfo>,
}

/// Flyout/menu kinds accepted by [`open_flyout`] — the ExplorerPatcher-style
/// restoration of the system flyouts and full menus. Both the Windows
/// implementation and the stub accept exactly this set.
pub const FLYOUT_KINDS: &[&str] = &[
    "start",
    "search",
    "quick_settings",
    "task_view",
    "volume_mixer",
    "taskbar_settings",
    "task_manager",
    "power",
];

/// Whether `kind` is one of [`FLYOUT_KINDS`].
pub fn is_known_flyout(kind: &str) -> bool {
    FLYOUT_KINDS.contains(&kind)
}

/// The error both implementations return for an unknown flyout kind.
pub(crate) fn unknown_flyout(kind: &str) -> ShellError {
    ShellError(format!("unknown flyout kind \"{kind}\""))
}

/// Master-volume scalar (0.0..=1.0) → percent, rounded half-up and clamped
/// to 0..=100. NaN and negative inputs degrade to 0; `>1.0` saturates at 100.
pub fn percent_from_scalar(scalar: f32) -> u8 {
    if scalar.is_nan() {
        return 0;
    }
    let scaled = (scalar * 100.0).round();
    if scaled <= 0.0 {
        0
    } else if scaled >= 100.0 {
        100
    } else {
        scaled as u8
    }
}

// SYSTEM_POWER_STATUS.BatteryFlag bits (MSDN): 0x01/0x02 ⇒ a battery is
// present, 0x04 ⇒ charging, 0x08 ⇒ the system has no battery.
const BATTERY_FLAG_PRESENT: u8 = 0x01;
const BATTERY_FLAG_LOW: u8 = 0x02;
// MSDN SYSTEM_POWER_STATUS.BatteryFlag: 0x04 = charging, 0x08 = system has
// NO battery (inverted — easy to get wrong).
const BATTERY_FLAG_CHARGING: u8 = 0x04;
const BATTERY_FLAG_NO_SYSTEM_BATTERY: u8 = 0x08;
/// BatteryLifePercent value meaning "the OS does not know".
const BATTERY_LIFE_UNKNOWN: u8 = 255;

/// `GetSystemPowerStatus` fields → [`BatteryInfo`], encoding the MSDN rules:
/// life 255 ⇒ unknown ⇒ `None`; 0x08 (no system battery) or no battery bits ⇒
/// `None`; 0x04 ⇒ charging. Kept free of Win32 types so the rules are
/// unit-testable off-Windows.
pub fn battery_from_flags(life: u8, flags: u8) -> Option<BatteryInfo> {
    if flags & BATTERY_FLAG_NO_SYSTEM_BATTERY != 0 {
        return None;
    }
    let has_battery = flags & (BATTERY_FLAG_PRESENT | BATTERY_FLAG_LOW) != 0;
    if !has_battery || life == BATTERY_LIFE_UNKNOWN {
        return None;
    }
    Some(BatteryInfo {
        has_battery: true,
        percent: life.min(100),
        charging: flags & BATTERY_FLAG_CHARGING != 0,
    })
}

/// Error surfaced to the tauri layer; serialized as a plain string so the
/// frontend can show it directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellError(pub String);

impl std::fmt::Display for ShellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ShellError {}

impl Serialize for ShellError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl From<std::io::Error> for ShellError {
    fn from(e: std::io::Error) -> Self {
        ShellError(e.to_string())
    }
}

/// Whether a window with this title belongs on the bar: it must have a
/// title and not be one of our own bar windows.
pub fn should_show_in_bar(title: &Option<String>) -> bool {
    match title {
        Some(t) => !t.trim().is_empty() && !t.eq_ignore_ascii_case(OWN_WINDOW_TITLE),
        None => false,
    }
}

/// Sort key for the running-window strip: focused first, minimized last,
/// stable by id within a rank. Sort with `a.cmp(&b)` on the tuple.
pub fn window_sort_key(w: &WindowInfo) -> (u8, u64) {
    let rank = if w.focused {
        0
    } else if w.minimized {
        2
    } else {
        1
    };
    (rank, w.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win_info(
        id: u64,
        title: &str,
        process_id: u32,
        minimized: bool,
        focused: bool,
    ) -> WindowInfo {
        WindowInfo {
            id,
            title: title.to_string(),
            process_id,
            minimized,
            focused,
            exe_path: None,
        }
    }

    fn info(id: u64, minimized: bool, focused: bool) -> WindowInfo {
        win_info(id, "t", 1, minimized, focused)
    }

    #[test]
    fn should_show_in_bar_rejects_missing_and_blank_titles() {
        assert!(!should_show_in_bar(&None));
        assert!(!should_show_in_bar(&Some(String::new())));
        assert!(!should_show_in_bar(&Some("   ".into())));
    }

    #[test]
    fn should_show_in_bar_rejects_our_own_bar_title() {
        assert!(!should_show_in_bar(&Some(OWN_WINDOW_TITLE.into())));
        // case-insensitive: our own title must never slip through
        assert!(!should_show_in_bar(&Some("win11 taskbar redesign".into())));
    }

    #[test]
    fn should_show_in_bar_accepts_real_windows() {
        assert!(should_show_in_bar(&Some("Gmail — Mozilla Firefox".into())));
        assert!(should_show_in_bar(&Some("Win11 Taskbar".into())));
    }

    #[test]
    fn sort_key_orders_focused_then_resting_then_minimized() {
        let focused = info(9, false, true);
        let resting_a = info(2, false, false);
        let resting_b = info(1, false, false);
        let minimized = info(0, true, false);
        let mut v = [&minimized, &resting_a, &focused, &resting_b];
        v.sort_by_key(|w| window_sort_key(w));
        assert_eq!(v.iter().map(|w| w.id).collect::<Vec<_>>(), vec![9, 1, 2, 0]);
    }

    #[test]
    fn sort_key_is_stable_by_id_within_rank() {
        assert!(window_sort_key(&info(3, false, false)) < window_sort_key(&info(7, false, false)));
    }

    #[test]
    fn sort_key_focused_wins_even_if_marked_minimized() {
        // defensive: contradictory snapshot still sorts it first
        let weird = info(5, true, true);
        assert_eq!(window_sort_key(&weird), (0, 5));
    }

    #[test]
    fn shell_error_serializes_as_plain_string() {
        let json = serde_json::to_string(&ShellError("boom".into())).unwrap();
        assert_eq!(json, "\"boom\"");
    }

    #[test]
    fn shell_error_is_a_display_and_std_error() {
        let e = ShellError("nope".into());
        assert_eq!(e.to_string(), "nope");
        let boxed: Box<dyn std::error::Error> = Box::new(e.clone());
        assert_eq!(boxed.to_string(), "nope");
    }

    /// Pins the exact public contract the tauri layer compiles against.
    #[test]
    fn contract_signatures_hold() {
        let w = WindowInfo {
            id: 7,
            title: "t".into(),
            process_id: 3,
            minimized: false,
            focused: true,
            exe_path: Some("C:\\a.exe".into()),
        };
        let _: Vec<WindowInfo> = list_windows();
        let _: Result<(), ShellError> = focus_window(w.id);
        let _: Result<(), ShellError> = minimize_window(w.id);
        let _: Result<(), ShellError> = close_window(w.id);
        let _: Result<(), ShellError> = launch_app("notepad.exe", &["--flag".to_string()], false);
        let _: Option<Vec<u8>> = icon_png("notepad.exe", 32);
        let _: bool = should_show_in_bar(&Some("t".into()));
        let _: (u8, u64) = window_sort_key(&w);
        let _: u64 = w.id;
        let _: &String = &w.title;
        let _: u32 = w.process_id;
        let _: bool = w.minimized;
        let _: bool = w.focused;
        let _: &Option<String> = &w.exe_path;
        fn assert_error<E: std::error::Error + Serialize + Clone + std::fmt::Debug>(_: &E) {}
        assert_error(&ShellError("x".into()));
        let c = w.clone();
        assert_eq!(c, w);
    }

    #[test]
    fn percent_from_scalar_rounds_half_up_and_clamps() {
        // 1/8 steps are exact in binary, so the half-up boundary is exact:
        assert_eq!(percent_from_scalar(0.125), 13); // 12.5 → up
        assert_eq!(percent_from_scalar(0.375), 38); // 37.5 → up
        assert_eq!(percent_from_scalar(0.0), 0);
        assert_eq!(percent_from_scalar(0.5), 50);
        assert_eq!(percent_from_scalar(1.0), 100);
        // out-of-range scalars clamp instead of wrapping or panicking
        assert_eq!(percent_from_scalar(-0.5), 0);
        assert_eq!(percent_from_scalar(-0.004), 0);
        assert_eq!(percent_from_scalar(1.5), 100);
        assert_eq!(percent_from_scalar(f32::INFINITY), 100);
        assert_eq!(percent_from_scalar(f32::NEG_INFINITY), 0);
        assert_eq!(percent_from_scalar(f32::NAN), 0);
    }

    #[test]
    fn battery_none_when_no_battery_or_unknown_life() {
        assert_eq!(battery_from_flags(80, 0x00), None); // no battery bits ⇒ no battery
        assert_eq!(battery_from_flags(80, 0x08), None); // 0x08 = system has no battery
        assert_eq!(battery_from_flags(255, 0x01), None); // battery, but life unknown
        assert_eq!(battery_from_flags(255, 0x03), None);
        assert_eq!(battery_from_flags(255, 0x0B), None);
    }

    #[test]
    fn battery_present_bits_and_charging() {
        let b = battery_from_flags(42, 0x01).unwrap();
        assert!(b.has_battery);
        assert_eq!(b.percent, 42);
        assert!(!b.charging);
        // the low-battery bit also implies a battery
        let low = battery_from_flags(3, 0x02).unwrap();
        assert!(low.has_battery);
        assert_eq!(low.percent, 3);
        assert!(!low.charging);
        // charging flag (0x04) on either battery bit
        assert!(battery_from_flags(70, 0x01 | 0x04).unwrap().charging);
        assert!(battery_from_flags(70, 0x02 | 0x04).unwrap().charging);
        // 0x08 means NO system battery even combined with battery bits
        assert_eq!(battery_from_flags(70, 0x01 | 0x04 | 0x08), None);
        // defensive: a bogus >100 life still clamps instead of leaking
        assert_eq!(battery_from_flags(200, 0x01).unwrap().percent, 100);
    }

    #[test]
    fn system_status_round_trips_through_json() {
        let s = SystemStatus {
            battery: Some(BatteryInfo {
                has_battery: true,
                percent: 55,
                charging: true,
            }),
            network_connected: true,
            volume: Some(VolumeInfo {
                percent: 30,
                muted: false,
            }),
        };
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("\"has_battery\":true"));
        let back: SystemStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(back, s);
        // the neutral default serializes too (tauri layer must accept it)
        let default: SystemStatus =
            serde_json::from_str(&serde_json::to_string(&SystemStatus::default()).unwrap())
                .unwrap();
        assert_eq!(default, SystemStatus::default());
    }

    #[test]
    fn every_known_flyout_kind_is_recognised() {
        for kind in FLYOUT_KINDS {
            assert!(is_known_flyout(kind), "{kind} must be known");
        }
        assert!(!is_known_flyout("nope"));
        assert!(!is_known_flyout("Start")); // kinds are exact lowercase strings
    }

    #[test]
    fn unknown_flyout_kind_is_an_error_on_every_platform() {
        // only the unknown path is safe to call from a shared test: known
        // kinds perform real system actions on Windows
        let e = open_flyout("definitely-not-a-flyout").unwrap_err();
        assert!(e.0.contains("unknown flyout kind"), "got: {e}");
    }

    /// Pins the live-status contract the tauri layer compiles against.
    #[test]
    fn system_contract_signatures_hold() {
        let s = system_status();
        let _: bool = s.network_connected;
        let _: &Option<BatteryInfo> = &s.battery;
        let _: &Option<VolumeInfo> = &s.volume;
        if let Some(b) = &s.battery {
            let _: bool = b.has_battery;
            let _: u8 = b.percent;
            let _: bool = b.charging;
        }
        if let Some(v) = &s.volume {
            let _: u8 = v.percent;
            let _: bool = v.muted;
        }
        fn assert_ser<T: Serialize + Clone + std::fmt::Debug + serde::de::DeserializeOwned>(_: &T) {
        }
        assert_ser(&s);
        assert_ser(&s.battery);
        assert_ser(&s.volume);
        let _: Result<(), ShellError> = open_flyout("definitely-not-a-flyout");
        let _: u8 = percent_from_scalar(0.5);
        let _: Option<BatteryInfo> = battery_from_flags(50, 0x01);
        let _: bool = is_known_flyout("start");
    }
}
