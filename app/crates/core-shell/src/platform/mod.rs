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
    close_window, focus_window, icon_png, launch_app, list_windows, minimize_window,
};

#[cfg(not(target_os = "windows"))]
pub use stub::{close_window, focus_window, icon_png, launch_app, list_windows, minimize_window};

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
}
