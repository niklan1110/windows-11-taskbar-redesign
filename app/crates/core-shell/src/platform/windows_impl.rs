//! Windows implementation of the platform seam (architecture.md §3.1),
//! built on the `windows` crate (Win32, windows 0.58).
//!
//! Every call is best-effort at the data level (`exe_path`, `icon_png`
//! degrade to `None`) but reports control failures as [`ShellError`] so the
//! bar can show something honest.

use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    CloseHandle, BOOL, HANDLE, HWND, LPARAM, RPC_E_CHANGED_MODE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::Networking::WinInet::{InternetGetConnectedState, INTERNET_CONNECTION};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, SetActiveWindow, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_A, VK_LWIN, VK_S, VK_TAB,
};
use windows::Win32::UI::Shell::{
    SHGetFileInfoW, ShellExecuteW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, EnumWindows, GetForegroundWindow, GetIconInfo, GetWindowLongPtrW,
    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    PostMessageW, SetForegroundWindow, ShowWindow, GWL_EXSTYLE, HICON, ICONINFO, SW_MINIMIZE,
    SW_RESTORE, SW_SHOWNORMAL, WM_CLOSE, WS_EX_TOOLWINDOW,
};

use super::{
    battery_from_flags, percent_from_scalar, unknown_flyout, BatteryInfo, ShellError, SystemStatus,
    VolumeInfo, WindowInfo, OWN_WINDOW_TITLE,
};

/// Widens the snapshot id back to a native handle.
fn hwnd_of(id: u64) -> Result<HWND, ShellError> {
    if id == 0 {
        return Err(ShellError("invalid window id 0".into()));
    }
    Ok(HWND(id as *mut core::ffi::c_void))
}

/// UTF-16 with trailing NUL, for `PCWSTR` arguments.
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct EnumCtx {
    out: Vec<WindowInfo>,
    foreground: HWND,
}

unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // EnumWindows runs this on our own thread, so the borrow is sound and no
    // reentrancy is possible; failures just skip the window.
    let ctx = &mut *(lparam.0 as *mut EnumCtx);
    if hwnd.is_invalid() || !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
    if (ex_style as u32) & WS_EX_TOOLWINDOW.0 != 0 {
        return BOOL(1);
    }
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return BOOL(1);
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let written = GetWindowTextW(hwnd, &mut buf);
    if written <= 0 {
        return BOOL(1);
    }
    let title = String::from_utf16_lossy(&buf[..written as usize]);
    if title.trim().is_empty() || title.eq_ignore_ascii_case(OWN_WINDOW_TITLE) {
        return BOOL(1);
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    ctx.out.push(WindowInfo {
        id: hwnd.0 as u64,
        title,
        process_id: pid,
        minimized: IsIconic(hwnd).as_bool(),
        focused: !ctx.foreground.is_invalid() && ctx.foreground == hwnd,
        exe_path: exe_path_for_pid(pid),
    });
    BOOL(1)
}

/// All regular top-level windows, our own bar windows excluded.
pub fn list_windows() -> Vec<WindowInfo> {
    let mut ctx = EnumCtx {
        out: Vec::new(),
        foreground: unsafe { GetForegroundWindow() },
    };
    let lparam = LPARAM(&mut ctx as *mut EnumCtx as isize);
    // A failed enumeration degrades to whatever was collected; the bar
    // treats an unchanged/empty poll as "no change".
    let _ = unsafe { EnumWindows(Some(enum_proc), lparam) };
    ctx.out
}

/// Best-effort `C:\...\app.exe` for a pid; `None` on any failure (e.g.
/// protected processes or exited between enumeration and query).
fn exe_path_for_pid(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let handle: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, BOOL(0), pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut cch = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut cch,
        );
        let _ = CloseHandle(handle);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..cch as usize]))
    }
}

/// Restore if minimized, then push to the foreground. Foreground rights can
/// be denied by Windows (focus-stealing protection); we still report `Ok`
/// because the restore/activation attempt itself succeeded.
pub fn focus_window(id: u64) -> Result<(), ShellError> {
    let hwnd = hwnd_of(id)?;
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
        let _ = SetActiveWindow(hwnd);
    }
    Ok(())
}

pub fn minimize_window(id: u64) -> Result<(), ShellError> {
    let hwnd = hwnd_of(id)?;
    unsafe {
        let _ = ShowWindow(hwnd, SW_MINIMIZE);
    }
    Ok(())
}

/// Polite close — the app may prompt or ignore it, like Alt+F4.
pub fn close_window(id: u64) -> Result<(), ShellError> {
    let hwnd = hwnd_of(id)?;
    unsafe { PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)) }
        .map_err(|e| ShellError(format!("PostMessageW(WM_CLOSE) for {id}: {e}")))
}

/// Windows command-line quoting (CommandLineToArgvW-compatible): wrap in
/// quotes, doubling backslashes that precede a quote.
fn quote_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.bytes().any(|b| matches!(b, b' ' | b'\t' | b'"')) {
        return arg.to_string();
    }
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0usize;
    for c in arg.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(backslashes));
                backslashes = 0;
                out.push(c);
            }
        }
    }
    out.push_str(&"\\".repeat(backslashes * 2));
    out.push('"');
    out
}

/// Join args into a single quoted parameter string for `ShellExecuteW`.
pub(crate) fn join_quoted_args(args: &[String]) -> String {
    args.iter()
        .map(|a| quote_arg(a))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `ShellExecuteW` with verb `runas` (UAC prompt) or `open`.
pub fn launch_app(path: &str, args: &[String], as_admin: bool) -> Result<(), ShellError> {
    if path.trim().is_empty() {
        return Err(ShellError("launch path is empty".into()));
    }
    let file = to_wide(path);
    let params = to_wide(&join_quoted_args(args));
    let verb = if as_admin { w!("runas") } else { w!("open") };
    let ret = unsafe {
        ShellExecuteW(
            HWND::default(),
            verb,
            PCWSTR(file.as_ptr()),
            PCWSTR(params.as_ptr()),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecuteW returns an HINSTANCE; values <= 32 are error codes.
    let code = ret.0 as isize;
    if code > 32 {
        Ok(())
    } else {
        Err(ShellError(format!(
            "ShellExecuteW(\"{path}\") failed: {} ({})",
            code,
            shell_execute_error(code as u32)
        )))
    }
}

fn shell_execute_error(code: u32) -> &'static str {
    match code {
        0 => "out of memory or other resources",
        1 => "function not executed, try again (SE_ERR_NOERROR)",
        2 => "file not found",
        3 => "path not found",
        4 => "too many files open (SE_ERR_FNF/ACCESSDENIED class)",
        5 => "access denied",
        6 => "busy — try again later",
        7 => "out of memory",
        8 => "out of memory or other resources",
        11 => "invalid file name",
        12 => "invalid application directory",
        14 => "conflicting DDE transaction",
        15 => "DDE conversation failed",
        16 => "DDE timed out",
        17 => "DDE transaction failed",
        21 => "DDE transaction failed (SE_ERR_DDEFAIL class)",
        22 => "no shared file available",
        26 => "sharing violation",
        27 => "incomplete file association",
        28 => "DDE transaction timed out",
        29 => "DDE transaction failed",
        30 => "DDE transaction busy",
        31 => "no file association for this operation",
        32 => "DLL not found",
        _ => "unknown ShellExecuteW error",
    }
}

/// Extract the icon of an `.exe`/`.lnk`/any shell object as PNG bytes
/// (RGBA8, premultiplied alpha). `None` on any failure — the frontend has
/// fallback tiles.
///
/// `size` is advisory: the shell gives us the large icon (32px on the
/// default DPI) and the frontend scales it; keeping the parameter lets the
/// tauri layer cache per size.
pub fn icon_png(exe_or_lnk: &str, size: u32) -> Option<Vec<u8>> {
    if exe_or_lnk.trim().is_empty() || size == 0 {
        return None;
    }
    let path = to_wide(exe_or_lnk);
    unsafe {
        let mut info = SHFILEINFOW::default();
        let got = SHGetFileInfoW(
            PCWSTR(path.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if got == 0 || info.hIcon.is_invalid() {
            return None;
        }
        let png = icon_to_png(info.hIcon);
        // Always release the shell-created icon, even on conversion failure.
        let _ = DestroyIcon(info.hIcon);
        png
    }
}

/// HICON → 32bpp BGRA (via `GetIconInfo` + `GetDIBits`) → premultiplied
/// RGBA → PNG.
unsafe fn icon_to_png(hicon: HICON) -> Option<Vec<u8>> {
    let mut ii = ICONINFO::default();
    GetIconInfo(hicon, &mut ii).ok()?;

    let (bmp, use_mask) = if ii.hbmColor.is_invalid() {
        // monochrome icon: the AND mask carries the shape
        if ii.hbmMask.is_invalid() {
            return None;
        }
        (ii.hbmMask, true)
    } else {
        (ii.hbmColor, false)
    };

    let mut bm = BITMAP::default();
    let ok = GetObjectW(
        HGDIOBJ(bmp.0),
        std::mem::size_of::<BITMAP>() as i32,
        Some(&mut bm as *mut BITMAP as *mut core::ffi::c_void),
    );
    if ok == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
        cleanup_bitmaps(&ii);
        return None;
    }
    let (w, h) = (bm.bmWidth as u32, bm.bmHeight as u32);

    let rgba = if use_mask {
        bits_from_mask(bmp, w, h)
    } else {
        bits_from_color(bmp, w, h)
    };
    // Always release the bitmaps GetIconInfo allocated, then encode.
    cleanup_bitmaps(&ii);
    encode_png(w, h, &rgba?)
}

unsafe fn cleanup_bitmaps(ii: &ICONINFO) {
    if !ii.hbmColor.is_invalid() {
        let _ = DeleteObject(HGDIOBJ(ii.hbmColor.0));
    }
    if !ii.hbmMask.is_invalid() {
        let _ = DeleteObject(HGDIOBJ(ii.hbmMask.0));
    }
}

unsafe fn bits_from_color(hbmp: HBITMAP, w: u32, h: u32) -> Option<Vec<u8>> {
    let hdc: HDC = GetDC(HWND::default());
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32), // negative = top-down rows, no flip needed
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
    let lines = GetDIBits(
        hdc,
        hbmp,
        0,
        h,
        Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
        &mut bmi,
        DIB_RGB_COLORS,
    );
    ReleaseDC(HWND::default(), hdc);
    if lines != h as i32 {
        return None;
    }
    // BGRA, non-premultiplied → RGBA, premultiplied.
    for px in buf.as_chunks_mut::<4>().0 {
        let (b, g, r, a) = (px[0], px[1], px[2], px[3]);
        let alpha = a as u16;
        px[0] = ((r as u16 * alpha) / 255) as u8;
        px[1] = ((g as u16 * alpha) / 255) as u8;
        px[2] = ((b as u16 * alpha) / 255) as u8;
        px[3] = a;
    }
    Some(buf)
}

/// 1bpp AND mask: bit 0 = opaque pixel (black), bit 1 = transparent.
unsafe fn bits_from_mask(hbmp: HBITMAP, w: u32, h: u32) -> Option<Vec<u8>> {
    let hdc: HDC = GetDC(HWND::default());
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32), // top-down, matches the RGBA buffer layout
            biPlanes: 1,
            biBitCount: 1,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let row_bytes = (w.div_ceil(32) * 4) as usize;
    let mut mask = vec![0u8; row_bytes * h as usize];
    let lines = GetDIBits(
        hdc,
        hbmp,
        0,
        h,
        Some(mask.as_mut_ptr() as *mut core::ffi::c_void),
        &mut bmi,
        DIB_RGB_COLORS,
    );
    ReleaseDC(HWND::default(), hdc);
    if lines != h as i32 {
        return None;
    }
    let mut rgba = vec![0u8; (w as usize) * (h as usize) * 4];
    for y in 0..h as usize {
        for x in 0..w as usize {
            let bit = (mask[y * row_bytes + x / 8] >> (7 - (x % 8))) & 1;
            if bit == 0 {
                let i = (y * w as usize + x) * 4;
                rgba[i] = 0; // black
                rgba[i + 1] = 0;
                rgba[i + 2] = 0;
                rgba[i + 3] = 255; // opaque
            }
        }
    }
    Some(rgba)
}

fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().ok()?.write_image_data(rgba).ok()?;
    Some(out.into_inner())
}

// ---------------------------------------------------------------------------
// Live system state (battery / network / volume) + system flyout actions.
// Mirrors what ExplorerPatcher / TranslucentTB / TaskbarX read from the OS;
// every probe is best-effort and `system_status` never panics.
// ---------------------------------------------------------------------------

/// `GetSystemPowerStatus` → [`BatteryInfo`]; `None` when the call fails, no
/// battery is installed, or the OS reports unknown life (255).
fn probe_battery() -> Option<BatteryInfo> {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
    battery_from_flags(status.BatteryLifePercent, status.BatteryFlag)
}

/// `InternetGetConnectedState` — any non-zero connection flag means the
/// machine believes it is online.
fn probe_network() -> bool {
    let mut flags = INTERNET_CONNECTION(0);
    unsafe { InternetGetConnectedState(&mut flags, 0) }.is_ok() && flags.0 != 0
}

/// Master volume of the default render endpoint via
/// `MMDeviceEnumerator → IMMDevice → IAudioEndpointVolume`.
///
/// COM threading: `CoInitializeEx` is refcounted per thread. S_OK/S_FALSE
/// means our call added a reference (so we uninitialize); `RPC_E_CHANGED_MODE`
/// means the thread already lives in another apartment (e.g. the tauri
/// runtime owns it) — we use it as-is and must not uninitialize.
fn probe_volume() -> Option<VolumeInfo> {
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let we_initialized = hr.is_ok();
    if !we_initialized && hr != RPC_E_CHANGED_MODE {
        return None;
    }
    let info = probe_volume_inner();
    if we_initialized {
        unsafe { CoUninitialize() };
    }
    info
}

fn probe_volume_inner() -> Option<VolumeInfo> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let endpoint_volume = device
            .Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
            .ok()?;
        let scalar = endpoint_volume.GetMasterVolumeLevelScalar().ok()?;
        let muted = endpoint_volume.GetMute().ok()?.as_bool();
        Some(VolumeInfo {
            percent: percent_from_scalar(scalar),
            muted,
        })
    }
}

/// Live tray-cluster snapshot. Each probe degrades to its neutral value on
/// any Win32/COM failure, and `catch_unwind` backstops the never-panic
/// promise against unexpected internal panics.
pub fn system_status() -> SystemStatus {
    SystemStatus {
        battery: std::panic::catch_unwind(probe_battery).unwrap_or_default(),
        network_connected: std::panic::catch_unwind(probe_network).unwrap_or_default(),
        volume: std::panic::catch_unwind(probe_volume).unwrap_or_default(),
    }
}

/// One keyboard event as `SendInput` expects it.
fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    Default::default()
                },
                ..Default::default()
            },
        },
    }
}

fn send_inputs(inputs: &[INPUT]) -> Result<(), ShellError> {
    let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        Err(ShellError(format!(
            "SendInput inserted {sent} of {} inputs",
            inputs.len()
        )))
    }
}

/// Win-down, key-down, key-up, Win-up — the standard Win+<key> chord.
fn send_win_chord(vk: VIRTUAL_KEY) -> Result<(), ShellError> {
    send_inputs(&[
        key(VK_LWIN, false),
        key(vk, false),
        key(vk, true),
        key(VK_LWIN, true),
    ])
}

/// Open the real system flyout/menu (ExplorerPatcher-style restoration).
/// Known kinds are exactly [`super::FLYOUT_KINDS`]; anything else is a
/// [`ShellError`].
pub fn open_flyout(kind: &str) -> Result<(), ShellError> {
    match kind {
        // Start menu: a bare Win tap (down + up), no chord.
        "start" => send_inputs(&[key(VK_LWIN, false), key(VK_LWIN, true)]),
        "search" => send_win_chord(VK_S),
        "quick_settings" => send_win_chord(VK_A),
        "task_view" => send_win_chord(VK_TAB),
        "volume_mixer" => {
            let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
            launch_app(&format!("{windir}\\System32\\SndVol.exe"), &[], false)
        }
        "taskbar_settings" => launch_app("ms-settings:personalization-taskbar", &[], false),
        "task_manager" => launch_app("taskmgr", &[], false),
        "power" => launch_app("ms-settings:batterystatus", &[], false),
        _ => Err(unknown_flyout(kind)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quote_arg_leaves_plain_words_alone() {
        assert_eq!(quote_arg("notepad.exe"), "notepad.exe");
        assert_eq!(quote_arg(""), "\"\"");
    }

    #[test]
    fn quote_arg_quotes_spaces_and_escapes_quotes() {
        assert_eq!(quote_arg("a b"), "\"a b\"");
        assert_eq!(quote_arg(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(
            quote_arg(r#"C:\path with space\"#),
            r#""C:\path with space\""#
        );
    }

    #[test]
    fn join_quoted_args_joins_with_spaces() {
        let args = vec!["file name.txt".to_string(), "--flag".to_string()];
        assert_eq!(join_quoted_args(&args), "\"file name.txt\" --flag");
        assert_eq!(join_quoted_args(&[]), "");
    }

    #[test]
    fn list_windows_smoke_returns_parseable_snapshot() {
        // Headless CI has no desktop, so this may be empty; it must simply
        // not crash and ids must be non-zero.
        for w in list_windows() {
            assert_ne!(w.id, 0);
            assert!(!w.title.trim().is_empty());
        }
    }

    #[test]
    fn zero_id_is_a_clean_error() {
        assert!(focus_window(0).is_err());
        assert!(minimize_window(0).is_err());
        assert!(close_window(0).is_err());
    }

    #[test]
    fn launch_rejects_empty_path_and_maps_errors() {
        assert!(launch_app("", &[], false).is_err());
        // missing drive ⇒ SE_ERR_FNF/PNF depending on the machine — the
        // promise is a mapped ShellError, not one specific code.
        let e = launch_app("Z:\\definitely-missing-9f3a.exe", &[], false).unwrap_err();
        assert!(
            e.0.contains("ShellExecuteW") && e.0.contains("failed"),
            "got: {e}"
        );
    }

    #[test]
    fn system_status_never_panics_and_is_plausible() {
        // Headless CI may report all-neutral values; the promise is no
        // panic and only in-range numbers where probes succeeded.
        let s = system_status();
        if let Some(b) = &s.battery {
            assert!(b.has_battery);
            assert!(b.percent <= 100);
        }
        if let Some(v) = &s.volume {
            assert!(v.percent <= 100);
        }
    }

    #[test]
    fn open_flyout_rejects_unknown_kind() {
        // Only the unknown path is exercised: known kinds synthesize real
        // input or launch real processes, which a CI test must not do.
        let e = open_flyout("not-a-flyout").unwrap_err();
        assert!(e.0.contains("unknown flyout kind"), "got: {e}");
    }
}
