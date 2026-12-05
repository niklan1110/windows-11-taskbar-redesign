//! Win11 Taskbar Redesign — Tauri 2.x shell.
//!
//! Thin IPC surface over the core crates; all logic lives in `core-*`.
//! Windows defined in `tauri.conf.json`: `bar` (Chrome Bloom, transparent,
//! always-on-top), `search`, `settings`. The tray mirror is feature-flagged
//! off (architecture.md §3.7). Compile gate: the `app-windows` CI job
//! (`cargo build --workspace` on `windows-latest`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, Emitter, State, WebviewUrl, WebviewWindowBuilder};

use core_ai::{build_provider, ChatRequest, InMemoryKeyStore, KeyStore, Registry};
use core_search::{calc_eval as core_calc_eval, SearchItem, SearchService};
use core_settings::{ChangeBus, Settings, SettingsStore};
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

#[tauri::command]
fn settings_get(state: State<'_, AppState>) -> Result<Settings, String> {
    state.store.load().map_err(|e| e.to_string())
}

#[tauri::command]
fn settings_set(state: State<'_, AppState>, settings: Settings) -> Result<Settings, String> {
    state
        .bus
        .apply(&state.store, settings)
        .map_err(|e| e.to_string())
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

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// `%LOCALAPPDATA%\updates\` on Windows (temp dir elsewhere).
fn update_dir() -> PathBuf {
    std::env::temp_dir().join("win11-taskbar-redesign-updates")
}

/// Bar window factory — one per monitor in stage 05, positioned with
/// `core_shell::BarGeometry` from settings. The default three windows come
/// from `tauri.conf.json`; this stays for runtime (re-)creation.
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

/// Tray mirror seam — inert unless built with `--features tray` (§3.7).
fn init_tray(_app: &AppHandle) {
    #[cfg(feature = "tray")]
    {
        // Stage 08: Shell_NotifyIcon message bridge → core_shell::tray events.
    }
}

fn main() {
    let store = SettingsStore::with_default_dir().unwrap_or_else(|_| {
        SettingsStore::new(std::env::temp_dir().join("win11-taskbar-redesign"))
    });
    let state = AppState {
        store,
        bus: ChangeBus::new(),
        keys: Box::new(InMemoryKeyStore::default()),
        search: SearchService::new(),
        update: Mutex::new(UpdateState::default()),
    };

    tauri::Builder::default()
        .manage(state)
        .setup(|app| {
            init_tray(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            settings_get,
            settings_set,
            search_query,
            calc_eval,
            ai_chat_start,
            updater_check,
            updater_download,
            updater_install,
            voice_start
        ])
        .run(tauri::generate_context!())
        .expect("error while running Win11 Taskbar Redesign");
}
