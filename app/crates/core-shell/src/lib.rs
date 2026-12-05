//! Taskbar shell logic (architecture.md §3.1).
//!
//! Pure logic only: geometry math, the running-window focus/minimize state
//! machine, and the auto-hide state machine. OS windowing enters through the
//! narrow [`platform`] seam (window enumeration, focus/minimize/close,
//! launch, icon extraction); everything else here is unit-testable
//! off-platform.

pub mod autohide;
pub mod geometry;
pub mod platform;
pub mod windows_model;

#[cfg(feature = "tray")]
pub mod tray;

pub use autohide::{AutoHide, AutoHideEvent, AutoHideState};
pub use geometry::{BarGeometry, BarRect, MonitorSize};
pub use platform::{
    battery_from_flags, close_window, focus_window, icon_png, launch_app, list_windows,
    minimize_window, open_flyout, percent_from_scalar, should_show_in_bar, system_status,
    window_sort_key, BatteryInfo, ShellError, SystemStatus, VolumeInfo, WindowInfo,
};
pub use windows_model::{ClickOutcome, RunningWindow, TaskbarModel, WindowState};
