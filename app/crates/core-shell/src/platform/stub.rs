//! Off-Windows implementation of the platform seam: the bar is a Windows
//! product, but the UI dev loop must run on Linux, so every control call is
//! a successful no-op and there are no windows to list.

use std::process::Command;

use super::{is_known_flyout, unknown_flyout, ShellError, SystemStatus, WindowInfo};

pub fn list_windows() -> Vec<WindowInfo> {
    Vec::new()
}

pub fn focus_window(_id: u64) -> Result<(), ShellError> {
    Ok(())
}

pub fn minimize_window(_id: u64) -> Result<(), ShellError> {
    Ok(())
}

pub fn close_window(_id: u64) -> Result<(), ShellError> {
    Ok(())
}

/// Plain paths only: execute directly when `path` is a runnable file,
/// otherwise hand it to `xdg-open`. `as_admin` has no meaning here.
pub fn launch_app(path: &str, args: &[String], as_admin: bool) -> Result<(), ShellError> {
    if path.trim().is_empty() {
        return Err(ShellError("launch path is empty".into()));
    }
    if as_admin {
        return Err(ShellError(
            "run-as-admin is only supported on Windows".into(),
        ));
    }
    let child = if is_runnable_file(path) {
        Command::new(path).args(args).spawn()
    } else {
        Command::new("xdg-open").arg(path).args(args).spawn()
    }
    .map_err(|e| ShellError(format!("launch \"{path}\": {e}")))?;
    // Fire-and-forget like ShellExecuteW: success means it started.
    let _ = child.id();
    Ok(())
}

fn is_runnable_file(path: &str) -> bool {
    use std::fs::metadata;
    use std::os::unix::fs::PermissionsExt;
    match metadata(path) {
        Ok(md) => md.is_file() && md.permissions().mode() & 0o111 != 0,
        Err(_) => false,
    }
}

/// No shell icon extraction off-Windows — the frontend shows fallback tiles.
pub fn icon_png(_exe_or_lnk: &str, _size: u32) -> Option<Vec<u8>> {
    None
}

/// Dev-loop parity: a desktop-PC-shaped status — no battery, no volume
/// probe, network up — so the tray cluster renders without Windows.
pub fn system_status() -> SystemStatus {
    SystemStatus {
        battery: None,
        network_connected: true,
        volume: None,
    }
}

/// Flyouts cannot be opened off-Windows, but the accept/reject contract
/// matches the Windows implementation's `open_flyout` exactly.
pub fn open_flyout(kind: &str) -> Result<(), ShellError> {
    if is_known_flyout(kind) {
        Ok(())
    } else {
        Err(unknown_flyout(kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_listing_is_empty_off_windows() {
        assert!(list_windows().is_empty());
    }

    #[test]
    fn control_calls_are_noop_ok() {
        assert!(focus_window(1234).is_ok());
        assert!(minimize_window(1234).is_ok());
        assert!(close_window(1234).is_ok());
        // even id 0 succeeds: the dev loop must never see spurious errors
        assert!(focus_window(0).is_ok());
    }

    #[test]
    fn icon_png_is_none_off_windows() {
        assert_eq!(icon_png("/usr/bin/true", 32), None);
        assert_eq!(icon_png("", 32), None);
    }

    #[test]
    fn launch_rejects_empty_and_admin() {
        assert!(launch_app("", &[], false).is_err());
        assert!(launch_app("x", &[], true).is_err());
    }

    #[test]
    fn launch_spawns_runnable_files() {
        // /bin/true exists and is executable everywhere tests run here;
        // spawn success is what launch_app promises.
        assert!(launch_app("/bin/true", &[], false).is_ok());
        // unknown non-file paths fall through to xdg-open; when it is
        // missing the spawn error surfaces as ShellError, never a panic.
        let r = launch_app("definitely-not-a-path-9f3a", &[], false);
        assert!(r.is_ok() || r.unwrap_err().0.contains("launch"));
    }

    #[test]
    fn system_status_is_desktop_shaped_off_windows() {
        let s = system_status();
        assert!(s.battery.is_none());
        assert!(s.volume.is_none());
        assert!(s.network_connected);
    }

    #[test]
    fn known_flyouts_succeed_and_unknown_ones_fail_off_windows() {
        for kind in [
            "start",
            "search",
            "quick_settings",
            "task_view",
            "volume_mixer",
            "taskbar_settings",
            "task_manager",
            "power",
        ] {
            assert!(open_flyout(kind).is_ok(), "{kind} must be accepted");
        }
        let e = open_flyout("quick-settings").unwrap_err(); // exact-match kinds
        assert!(e.0.contains("unknown flyout kind"), "got: {e}");
    }
}
