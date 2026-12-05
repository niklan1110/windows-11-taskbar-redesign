//! Win11 Taskbar Redesign — Tauri 2.x shell.
//!
//! Thin IPC surface over the core crates; all logic lives in `core-*`.
//! Windows defined in `tauri.conf.json`: `bar` (Chrome Bloom, transparent,
//! always-on-top), `search`, `settings`. The bar is positioned at the screen
//! edge from `Settings.bar` (stage 05). The tray mirror is feature-flagged
//! off (architecture.md §3.7). Compile gate: the mingw cross-check locally,
//! `Build Windows image` workflow on `windows-latest`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl,
    WebviewWindowBuilder,
};

use core_ai::{build_provider, ChatRequest, KeyStore, Registry};
use core_search::{calc_eval as core_calc_eval, FrequencyDb, SearchItem, SearchService};
use core_settings::{BarPosition, ChangeBus, Settings, SettingsStore};
use core_shell::{
    close_window, focus_window, icon_png, launch_app as shell_launch_app, list_windows,
    minimize_window, WindowInfo,
};
use core_updater::{
    download_asset, fetch_latest, install, is_newer, parse_checksums, verify_file, Checksums,
    InstallOutcome, InstallStrategy, ReleaseInfo, UpdateError, OWNER_REPO,
};
use core_voice::VoiceEngine;

/// Shared process state (one instance, managed by Tauri).
struct AppState {
    store: SettingsStore,
    bus: ChangeBus,
    keys: Box<dyn KeyStore>,
    search: SearchService,
    update: Mutex<UpdateState>,
}

/// Stash between check → download → install so each settings button does
/// exactly one step.
#[derive(Default)]
struct UpdateState {
    release: Option<ReleaseInfo>,
    verified_file: Option<PathBuf>,
}

#[derive(Serialize)]
struct UpdateInfo {
    current: String,
    latest: String,
    update_available: bool,
    changelog: String,
    asset: Option<String>,
}

/// A search result as handed back from the UI for opening.
#[derive(Debug, Deserialize)]
struct ResultRef {
    kind: String,
    #[allow(dead_code)]
    title: String,
    path: Option<String>,
}

#[tauri::command]
fn settings_get(state: State<'_, AppState>) -> Result<Settings, String> {
    state.store.load().map_err(|e| e.to_string())
}

#[tauri::command]
fn settings_set(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    let applied = state
        .bus
        .apply(&state.store, settings)
        .map_err(|e| e.to_string())?;
    position_bar(&app, &applied);
    Ok(applied)
}

#[tauri::command]
fn search_query(state: State<'_, AppState>, q: String) -> Vec<SearchItem> {
    let settings = state.store.load().unwrap_or_default();
    let ctx = core_search::service::QueryCtx {
        now_ms: now_ms(),
        web_opt_in: settings.search.web_opt_in,
        max_results: 25,
    };
    state.search.search(&q, &ctx)
}

#[tauri::command]
fn calc_eval(expr: String) -> Result<String, String> {
    core_calc_eval(&expr)
        .map(|v| v.to_string())
        .map_err(|e| e.to_string())
}

/// Open a search result: apps/files via ShellExecute (default handler for
/// files), web only when the user opted in (F3 — never silent Bing).
#[tauri::command]
fn open_result(
    state: State<'_, AppState>,
    item: ResultRef,
    as_admin: Option<bool>,
) -> Result<(), String> {
    let settings = state.store.load().unwrap_or_default();
    match item.kind.as_str() {
        "app" => {
            let path = item.path.as_deref().ok_or("app result without path")?;
            state.search.record_launch(path, now_ms());
            shell_launch_app(path, &[], as_admin.unwrap_or(false)).map_err(|e| e.to_string())
        }
        "file" => {
            let path = item.path.as_deref().ok_or("file result without path")?;
            shell_launch_app(path, &[], as_admin.unwrap_or(false)).map_err(|e| e.to_string())
        }
        "web" => {
            if !settings.search.web_opt_in {
                return Err("web results are disabled (Settings → Search)".into());
            }
            let url = item.path.as_deref().ok_or("web result without url")?;
            shell_launch_app(url, &[], false).map_err(|e| e.to_string())
        }
        _ => Ok(()),
    }
}

#[tauri::command]
fn launch_app(
    state: State<'_, AppState>,
    path: String,
    args: Option<Vec<String>>,
    as_admin: Option<bool>,
) -> Result<(), String> {
    state.search.record_launch(&path, now_ms());
    shell_launch_app(&path, &args.unwrap_or_default(), as_admin.unwrap_or(false))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn window_list() -> Vec<WindowInfo> {
    list_windows()
}

#[tauri::command]
fn window_focus(id: u64) -> Result<(), String> {
    focus_window(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn window_minimize(id: u64) -> Result<(), String> {
    minimize_window(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn window_close(id: u64) -> Result<(), String> {
    close_window(id).map_err(|e| e.to_string())
}

/// Base64 PNG data-url for an exe/lnk, or null → UI draws a fallback tile.
#[tauri::command]
fn app_icon(path: String, size: Option<u32>) -> Option<String> {
    let bytes = icon_png(&path, size.unwrap_or(48))?;
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    Some(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

fn show_window(app: &AppHandle, label: &str) -> Result<(), String> {
    let w = app
        .get_webview_window(label)
        .ok_or_else(|| format!("no window '{label}'"))?;
    w.show().map_err(|e| e.to_string())?;
    w.set_focus().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn open_search(app: AppHandle) -> Result<(), String> {
    show_window(&app, "search")
}

#[tauri::command]
fn close_search(app: AppHandle) -> Result<(), String> {
    let w = app
        .get_webview_window("search")
        .ok_or("no window 'search'")?;
    w.hide().map_err(|e| e.to_string())
}

#[tauri::command]
fn open_settings(app: AppHandle) -> Result<(), String> {
    show_window(&app, "settings")
}

#[tauri::command]
fn app_quit(app: AppHandle) {
    app.exit(0)
}

#[tauri::command]
fn bar_reposition(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let settings = state.store.load().map_err(|e| e.to_string())?;
    position_bar(&app, &settings);
    Ok(())
}

/// Windows 11 taskbar thickness in logical px (Fluent default 48px). The bar
/// window spans the whole screen edge like the native taskbar; content width
/// adapts in CSS, so no fixed pill width lives in Rust anymore.
const BAR_THICK_LOGICAL: f64 = 48.0;

/// Place the bar window flush against the configured screen edge (F1) as a
/// full-edge strip: bottom/top span the monitor width, left/right span its
/// height; thickness follows `bar.scale` × monitor DPI. Alignment of the
/// centered icon group is a CSS concern (`Settings.bar.alignment` →
/// `body[data-align]` in the UI).
fn position_bar(app: &AppHandle, settings: &Settings) {
    let Some(bar) = app.get_webview_window("bar") else {
        return;
    };
    let Ok(Some(monitor)) = app.primary_monitor() else {
        return;
    };
    let m = monitor.size();
    let total = monitor.scale_factor() * f64::from(settings.bar.scale);
    let thick = (BAR_THICK_LOGICAL * total).max(32.0) as u32;

    let (w, h, x, y) = match settings.bar.position {
        BarPosition::Top | BarPosition::Bottom => {
            let y = match settings.bar.position {
                BarPosition::Top => 0,
                _ => m.height.saturating_sub(thick) as i32,
            };
            (m.width, thick, 0, y)
        }
        BarPosition::Left | BarPosition::Right => {
            let x = match settings.bar.position {
                BarPosition::Left => 0,
                _ => m.width.saturating_sub(thick) as i32,
            };
            (thick, m.height, x, 0)
        }
    };

    let _ = bar.set_size(PhysicalSize::new(w, h));
    let _ = bar.set_position(PhysicalPosition::new(x, y));
    let _ = bar.set_always_on_top(true);

    // Authentic Windows 11 material behind the bar. Mica fails gracefully on
    // Win10 (the CSS dark fill is the fallback), and effect errors are
    // non-fatal by design.
    #[cfg(target_os = "windows")]
    {
        let _ = bar.set_effects(tauri::utils::config::WindowEffectsConfig {
            effects: vec![tauri::utils::WindowEffect::MicaDark],
            ..Default::default()
        });
    }
}

/// Streams the answer to the search window via `ai://chunk` events
/// (`{provider, text, done}`).
#[tauri::command]
fn ai_chat_start(
    app: AppHandle,
    state: State<'_, AppState>,
    provider_id: Option<String>,
    prompt: String,
) -> Result<(), String> {
    let settings = state.store.load().map_err(|e| e.to_string())?;
    let registry = Registry {
        providers: settings.ai.providers.clone(),
    };
    let cfg = provider_id
        .as_deref()
        .and_then(|id| registry.get(id))
        .or_else(|| registry.active(settings.ai.active.as_deref()))
        .ok_or("no provider configured")?
        .clone();
    let provider = build_provider(&cfg, state.keys.as_ref());
    // F4 integrated search: read-only local pass first, top paths offered
    // to the model so answers cite real files (chip-able in the panel).
    let ctx = core_search::service::QueryCtx {
        now_ms: now_ms(),
        web_opt_in: false,
        max_results: core_ai::grounding::MAX_GROUNDING_RESULTS,
    };
    let paths: Vec<String> = state
        .search
        .search(&prompt, &ctx)
        .into_iter()
        .filter_map(|item| item.path)
        .collect();
    let prompt = core_ai::grounding::grounded_prompt(&prompt, &paths);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<core_ai::ChatChunk>();
    let app_for_task = app.clone();
    let id = cfg.id.clone();
    tauri::async_runtime::spawn(async move {
        let pump = async move {
            while let Some(chunk) = rx.recv().await {
                let _ = app_for_task.emit(
                    "ai://chunk",
                    json!({"provider": id, "text": chunk.text, "done": chunk.done}),
                );
                if chunk.done {
                    break;
                }
            }
        };
        let (_, _) = tokio::join!(provider.stream(ChatRequest::new(prompt), tx), pump);
    });
    Ok(())
}

/// Store an API key for a provider in the OS credential store (F4: never in
/// settings.json, never logged).
#[tauri::command]
fn set_provider_key(
    state: State<'_, AppState>,
    provider_id: String,
    key: String,
) -> Result<(), String> {
    state.keys.set(&provider_id, &key)
}

/// Step 1 of §3.5: semver-gated check. `None` = repo has no releases yet
/// (graceful, matches barctl).
#[tauri::command]
async fn updater_check(state: State<'_, AppState>) -> Result<Option<UpdateInfo>, String> {
    let client = reqwest::Client::new();
    let current = env!("CARGO_PKG_VERSION").to_string();
    match fetch_latest(&client, OWNER_REPO).await {
        Ok(release) => {
            let update_available = is_newer(&release.tag_name, &current).unwrap_or(false);
            let info = UpdateInfo {
                current,
                latest: release.tag_name.clone(),
                update_available,
                changelog: release.body.clone(),
                asset: release.binary_asset().map(|a| a.name.clone()),
            };
            state.update.lock().unwrap().release = Some(release);
            Ok(Some(info))
        }
        Err(UpdateError::NoReleases(_)) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Step 2: stream the asset with `updater://progress` events, then verify
/// SHA-256 against the release's CHECKSUMS.txt (mismatch deletes the file
/// and fails — install can never see an unverified file).
#[tauri::command]
async fn updater_download(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let release = {
        let guard = state.update.lock().unwrap();
        guard.release.clone().ok_or("run updater_check first")?
    };
    let checksums_asset = release
        .checksums_asset()
        .ok_or_else(|| UpdateError::ChecksumsMissing.to_string())?;
    let binary = release
        .binary_asset()
        .ok_or_else(|| UpdateError::AssetMissing.to_string())?;
    let client = reqwest::Client::new();
    let checksums_text = client
        .get(&checksums_asset.browser_download_url)
        .header(
            reqwest::header::USER_AGENT,
            "win11-taskbar-redesign-updater",
        )
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    let checksums: Checksums = parse_checksums(&checksums_text);

    let dest = update_dir().join(&binary.name);
    download_asset(
        &client,
        &binary.browser_download_url,
        &dest,
        |done, total| {
            let _ = app.emit("updater://progress", json!({"done": done, "total": total}));
        },
    )
    .await
    .map_err(|e| e.to_string())?;
    verify_file(&dest, &checksums).map_err(|e| e.to_string())?;

    state.update.lock().unwrap().verified_file = Some(dest.clone());
    Ok(dest.to_string_lossy().into_owned())
}

/// Step 3: portable swap (or the off-platform "would install" stub).
#[tauri::command]
fn updater_install(state: State<'_, AppState>) -> Result<InstallOutcome, String> {
    let file = state
        .update
        .lock()
        .unwrap()
        .verified_file
        .clone()
        .ok_or("download and verify first — never install an unverified file")?;
    install(InstallStrategy::PortableSwap, &file, None).map_err(|e| e.to_string())
}

/// Voice is a seam only in v1: always reports unavailable (F-seam, §3.4).
#[tauri::command]
fn voice_start() -> Result<(), String> {
    core_voice::StubVoiceEngine
        .start()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Live tray state (battery / network / volume) — ExplorerPatcher-style
/// system mirroring; every probe degrades to None/false, never errors.
#[tauri::command]
fn system_status() -> core_shell::SystemStatus {
    core_shell::system_status()
}

/// Real system actions (SendInput Win-key chords + shell launches), modeled
/// on ExplorerPatcher's flyout restoration and Open-Shell's Start behavior.
#[tauri::command]
fn open_flyout(kind: String) -> Result<(), String> {
    core_shell::open_flyout(&kind).map_err(|e| e.to_string())
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Staging area for the verified download (temp dir; cleared per-install).
fn update_dir() -> PathBuf {
    std::env::temp_dir().join("win11-taskbar-redesign-updates")
}

/// Bar window factory — one per monitor in stage 05, positioned with
/// `position_bar`. The default three windows come from `tauri.conf.json`;
/// this stays for runtime (re-)creation.
#[allow(dead_code)]
fn create_bar_window(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "bar", WebviewUrl::App("index.html".into()))
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .resizable(false)
        .build()?;
    Ok(())
}

/// App-owned tray icon (§3.7 seam, `tray` feature): icon + menu
/// (Search…/Settings…/Quit). Full third-party tray *mirroring* (the
/// undocumented Shell tray broker) is deliberately out of v1 — see
/// stages/08_tray_mirror/output/tray-report.md.
fn init_tray(app: &AppHandle) {
    #[cfg(feature = "tray")]
    {
        use tauri::menu::{Menu, MenuItem};
        use tauri::tray::TrayIconBuilder;

        let Ok(search_i) = MenuItem::with_id(app, "tray-search", "Search…", true, None::<&str>)
        else {
            return;
        };
        let Ok(settings_i) =
            MenuItem::with_id(app, "tray-settings", "Settings…", true, None::<&str>)
        else {
            return;
        };
        let Ok(quit_i) = MenuItem::with_id(app, "tray-quit", "Quit", true, None::<&str>) else {
            return;
        };
        let Ok(menu) = Menu::with_items(app, &[&search_i, &settings_i, &quit_i]) else {
            return;
        };
        let mut builder = TrayIconBuilder::with_id("app-tray")
            .menu(&menu)
            .tooltip("Win11 Taskbar Redesign")
            .on_menu_event(|app, event| match event.id.as_ref() {
                "tray-search" => {
                    let _ = open_search(app.clone());
                }
                "tray-settings" => {
                    let _ = open_settings(app.clone());
                }
                "tray-quit" => app.exit(0),
                _ => {}
            });
        if let Some(icon) = app.default_window_icon() {
            builder = builder.icon(icon.clone());
        }
        let _ = builder.build(app);
    }
}

fn main() {
    let store = SettingsStore::with_default_dir().unwrap_or_else(|_| {
        SettingsStore::new(std::env::temp_dir().join("win11-taskbar-redesign"))
    });
    // Frequency/recency DB sits next to settings.json; degrade to unranked
    // search if the DB can't be opened rather than failing to start.
    let search = match FrequencyDb::create(&store.dir().join("frequency.redb")) {
        Ok(freq) => SearchService::new().with_freq(freq),
        Err(_) => SearchService::new(),
    };
    let keys: Box<dyn KeyStore> = {
        #[cfg(target_os = "windows")]
        {
            Box::new(core_ai::keys::WindowsCredentialKeyStore::new())
        }
        #[cfg(not(target_os = "windows"))]
        {
            Box::new(core_ai::InMemoryKeyStore::default())
        }
    };
    let state = AppState {
        store,
        bus: ChangeBus::new(),
        keys,
        search,
        update: Mutex::new(UpdateState::default()),
    };

    tauri::Builder::default()
        .manage(state)
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        let _ = open_search(app.clone());
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle();
            init_tray(handle);
            let settings = app.state::<AppState>().store.load().unwrap_or_default();
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            if let Err(e) = handle
                .global_shortcut()
                .register(settings.hotkeys.search.as_str())
            {
                // A taken/invalid hotkey must not stop the app from starting.
                eprintln!("hotkey {} not registered: {e}", settings.hotkeys.search);
            }
            position_bar(handle, &settings);
            if let Some(bar) = handle.get_webview_window("bar") {
                let _ = bar.show();
            }
            // Win11 places the panel bottom-center above the taskbar, like the start menu.
            if let Some(search) = handle.get_webview_window("search") {
                if let Ok(Some(m)) = handle.primary_monitor() {
                    if let Ok(size) = search.outer_size() {
                        let ms = m.size();
                        let th =
                            (BAR_THICK_LOGICAL * m.scale_factor() * f64::from(settings.bar.scale))
                                as u32;
                        let gap = (8.0 * m.scale_factor()) as u32;
                        let x = ms.width.saturating_sub(size.width) as i32 / 2;
                        let y = ms.height.saturating_sub(size.height + th + gap) as i32;
                        let _ = search.set_position(PhysicalPosition::new(x, y));
                    }
                }
                let _ = search.hide();
                // Hide on blur, like Win+Search (F3).
                let w = search.clone();
                search.on_window_event(move |ev| {
                    if let tauri::WindowEvent::Focused(false) = ev {
                        let _ = w.hide();
                    }
                });
            }
            if let Some(settings_w) = handle.get_webview_window("settings") {
                let _ = settings_w.center();
                let _ = settings_w.hide();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            settings_get,
            settings_set,
            search_query,
            calc_eval,
            open_result,
            launch_app,
            window_list,
            window_focus,
            window_minimize,
            window_close,
            app_icon,
            open_search,
            close_search,
            open_settings,
            app_quit,
            bar_reposition,
            set_provider_key,
            ai_chat_start,
            updater_check,
            updater_download,
            updater_install,
            system_status,
            open_flyout,
            voice_start
        ])
        .run(tauri::generate_context!())
        .expect("error while running Win11 Taskbar Redesign");
}
