//! Tray mirror types (§3.7), behind the `tray` feature (off by default).
//! Types only in the scaffold — the message-only-window bridge lands in
//! stage 08 behind this same seam.

use serde::{Deserialize, Serialize};

/// One icon rendered in the bar's tray cluster.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrayIcon {
    /// Stable owning-process identity.
    pub app_id: String,
    /// Cached PNG bytes (rendered into the bar).
    pub icon_png: Vec<u8>,
    pub tooltip: String,
    /// "Always show" pin persisted per icon.
    pub always_show: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayClick {
    Left,
    Right,
    Middle,
}

/// Events the bridge forwards to the bar frontend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayEvent {
    Added(TrayIcon),
    Updated(TrayIcon),
    Removed { app_id: String },
    Clicked { app_id: String, click: TrayClick },
}
