//! Taskbar shell logic (architecture.md §3.1).
//!
//! Pure logic only: geometry math, the running-window focus/minimize state
//! machine, and the auto-hide state machine. Real windowing lives in
//! `src-tauri` (Windows) and stays out of this crate so every rule here is
//! unit-testable off-platform.

pub mod autohide;
pub mod geometry;
pub mod windows_model;

#[cfg(feature = "tray")]
pub mod tray;

pub use autohide::{AutoHide, AutoHideEvent, AutoHideState};
pub use geometry::{BarGeometry, BarRect, MonitorSize};
pub use windows_model::{ClickOutcome, RunningWindow, TaskbarModel, WindowState};
