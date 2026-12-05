//! Running-window model + focus/minimize state machine (§3.1).
//!
//! On Windows this is fed by `SetWinEventHook` events; the rules themselves
//! are pure so taskbar click semantics are testable here.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowState {
    Focused,
    Resting,
    Minimized,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunningWindow {
    pub id: u64,
    /// Stable identity used to group windows per app (amber running bar).
    pub app_id: String,
    pub title: String,
    pub state: WindowState,
}

/// What a taskbar tile click did to a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickOutcome {
    Focused,
    Minimized,
    Restored,
    NotFound,
}

#[derive(Debug, Default, Clone)]
pub struct TaskbarModel {
    windows: Vec<RunningWindow>,
}

impl TaskbarModel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Track a new window (it enters as `Resting`), or refresh title of a
    /// known `id` (NAMECHANGE events).
    pub fn register(&mut self, id: u64, app_id: impl Into<String>, title: impl Into<String>) {
        match self.windows.iter_mut().find(|w| w.id == id) {
            Some(w) => w.title = title.into(),
            None => self.windows.push(RunningWindow {
                id,
                app_id: app_id.into(),
                title: title.into(),
                state: WindowState::Resting,
            }),
        }
    }

    pub fn close(&mut self, id: u64) -> bool {
        let before = self.windows.len();
        self.windows.retain(|w| w.id != id);
        self.windows.len() != before
    }

    /// Make `id` the focused window; the previously focused one goes to
    /// `Resting` (at most one focused window at a time).
    pub fn focus(&mut self, id: u64) -> bool {
        let Some(target) = self.windows.iter().position(|w| w.id == id) else {
            return false;
        };
        for (i, w) in self.windows.iter_mut().enumerate() {
            w.state = if i == target {
                WindowState::Focused
            } else if w.state == WindowState::Focused {
                WindowState::Resting
            } else {
                w.state
            };
        }
        true
    }

    pub fn minimize(&mut self, id: u64) -> bool {
        let Some(w) = self.windows.iter_mut().find(|w| w.id == id) else {
            return false;
        };
        w.state = WindowState::Minimized;
        true
    }

    /// Tile click semantics (Windows 11 parity): focused → minimize,
    /// resting → focus, minimized → restore + focus.
    pub fn click(&mut self, id: u64) -> ClickOutcome {
        let Some(state) = self.windows.iter().find(|w| w.id == id).map(|w| w.state) else {
            return ClickOutcome::NotFound;
        };
        match state {
            WindowState::Focused => {
                self.minimize(id);
                ClickOutcome::Minimized
            }
            WindowState::Resting => {
                self.focus(id);
                ClickOutcome::Focused
            }
            WindowState::Minimized => {
                self.focus(id);
                ClickOutcome::Restored
            }
        }
    }

    pub fn focused(&self) -> Option<u64> {
        self.windows
            .iter()
            .find(|w| w.state == WindowState::Focused)
            .map(|w| w.id)
    }

    pub fn state_of(&self, id: u64) -> Option<WindowState> {
        self.windows.iter().find(|w| w.id == id).map(|w| w.state)
    }

    /// App ids with at least one non-minimized window — drives the amber
    /// running indicator.
    pub fn running_apps(&self) -> Vec<String> {
        let mut apps: Vec<String> = self
            .windows
            .iter()
            .filter(|w| w.state != WindowState::Minimized)
            .map(|w| w.app_id.clone())
            .collect();
        apps.sort();
        apps.dedup();
        apps
    }

    pub fn windows(&self) -> &[RunningWindow] {
        &self.windows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> TaskbarModel {
        let mut m = TaskbarModel::new();
        m.register(1, "chrome", "Gmail");
        m.register(2, "excel", "Q4.xlsx");
        m.register(3, "music", "Now Playing");
        m
    }

    #[test]
    fn at_most_one_focused_window() {
        let mut m = model();
        assert!(m.focus(1));
        assert!(m.focus(2));
        assert_eq!(m.focused(), Some(2));
        assert_eq!(m.state_of(1), Some(WindowState::Resting));
    }

    #[test]
    fn click_cycle_matches_taskbar_semantics() {
        let mut m = model();
        assert_eq!(m.click(1), ClickOutcome::Focused);
        assert_eq!(m.state_of(1), Some(WindowState::Focused));
        assert_eq!(m.click(1), ClickOutcome::Minimized);
        assert_eq!(m.state_of(1), Some(WindowState::Minimized));
        assert_eq!(m.focused(), None);
        assert_eq!(m.click(1), ClickOutcome::Restored);
        assert_eq!(m.focused(), Some(1));
        assert_eq!(m.click(99), ClickOutcome::NotFound);
    }

    #[test]
    fn minimize_clears_focus() {
        let mut m = model();
        m.focus(3);
        m.minimize(3);
        assert_eq!(m.focused(), None);
        assert_eq!(m.state_of(3), Some(WindowState::Minimized));
    }

    #[test]
    fn running_apps_tracks_non_minimized_windows() {
        let mut m = model();
        m.register(4, "chrome", "Maps");
        assert_eq!(m.running_apps(), vec!["chrome", "excel", "music"]);
        m.minimize(1);
        m.minimize(4);
        assert_eq!(m.running_apps(), vec!["excel", "music"]);
        assert!(m.close(2));
        assert_eq!(m.running_apps(), vec!["music"]);
        assert!(!m.close(2));
    }

    #[test]
    fn register_updates_title_for_known_id() {
        let mut m = model();
        m.register(1, "chrome", "Calendar");
        assert_eq!(m.windows().len(), 3);
        assert_eq!(m.windows()[0].title, "Calendar");
    }
}
