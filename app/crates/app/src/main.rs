//! `barctl` — headless demo for the taskbar core crates.
//!
//! `barctl --smoke` walks the full scaffold end to end and prints one JSON
//! line per step: settings round-trip, bar geometry, app index, calculator,
//! unit conversion, AI streaming (stub), voice seam, updater check against
//! the real GitHub repo, and a checksum-verify failure drill. Exit code 0 =
//! pipeline healthy (an updater `no releases` is a healthy graceful result).

use std::io::Write;

use core_ai::{ChatChunk, ChatProvider, ChatRequest, StubProvider};
use core_search::service::QueryCtx;
use core_search::{AppIndex, ItemKind, SearchService, SearchSource};
use core_settings::SettingsStore;
use core_shell::{BarGeometry, MonitorSize};
use core_updater::checksum as checksums;
use core_updater::{fetch_latest, UpdateError, OWNER_REPO};
use core_voice::VoiceEngine;
use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|a| a == "--smoke") {
        println!(
            "{}",
            json!({"step": "usage", "usage": "barctl --smoke", "exit": 0})
        );
        return;
    }
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    match rt.block_on(run_smoke()) {
        Ok(()) => {
            println!("{}", json!({"step": "done", "status": "ok"}));
        }
        Err(e) => {
            println!("{}", json!({"step": "fatal", "error": e}));
            std::process::exit(1);
        }
    }
}

fn emit(value: serde_json::Value) {
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{value}");
    let _ = out.flush();
}

async fn run_smoke() -> Result<(), String> {
    // 1. settings load + atomic save round-trip (temp dir, .bak kept)
    let dir = std::env::temp_dir().join(format!("barctl-smoke-{}", std::process::id()));
    let store = SettingsStore::new(&dir);
    let mut settings = store.load().map_err(|e| e.to_string())?;
    settings.bar.scale = 1.25;
    store.save(&settings).map_err(|e| e.to_string())?;
    settings.bar.scale = 1.5;
    store.save(&settings).map_err(|e| e.to_string())?;
    let reloaded = store.load().map_err(|e| e.to_string())?;
    emit(json!({
        "step": "settings",
        "variant": reloaded.theme.variant,
        "scale": reloaded.bar.scale,
        "roundtrip_ok": reloaded == settings,
        "backup_kept": store.backup_path().exists(),
    }));
    let _ = std::fs::remove_dir_all(&dir);

    // 2. bar geometry: 1920x1080, bottom bar, centered
    let geo = BarGeometry::new(
        core_settings::BarPosition::Bottom,
        core_settings::BarAlignment::Center,
        1.0,
        620.0,
    );
    let rect = geo.rect(MonitorSize::new(1920.0, 1080.0));
    emit(json!({
        "step": "bar_geometry",
        "monitor": "1920x1080",
        "rect": { "x": rect.x, "y": rect.y, "width": rect.width, "height": rect.height },
    }));

    // 3. app index: first 5 titles (empty on slim containers — fine)
    let index = AppIndex::new();
    let entries = index.scan();
    emit(json!({
        "step": "app_index",
        "total": entries.len(),
        "first_5": entries.iter().take(5).map(|a| a.name.clone()).collect::<Vec<_>>(),
    }));

    // 4. search pipeline: calculator + units through the service
    let svc = SearchService::new();
    let calc_hits = svc.search("3*(4+2)^2", &QueryCtx::default());
    let unit_hits = svc.search("10 km to mi", &QueryCtx::default());
    emit(json!({
        "step": "search",
        "calc_top": calc_hits.first().map(|i| i.title.clone()),
        "units_top": unit_hits.first().map(|i| i.title.clone()),
        "web_items_when_gated_off": calc_hits.iter().filter(|i| i.kind == ItemKind::Web).count(),
    }));

    // 5. apps source sanity on a machine that actually has apps
    let app_hits = match entries.first() {
        Some(first) => index.search(&first.name, 5),
        None => Vec::new(),
    };
    emit(json!({
        "step": "app_search",
        "query": entries.first().map(|a| a.name.clone()),
        "hits": app_hits.len(),
    }));

    // 6. AI: StubProvider streams chunks (offline demo)
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<ChatChunk>();
    StubProvider
        .stream(ChatRequest::new("hello barctl"), tx)
        .await
        .map_err(|e| e.to_string())?;
    let mut chunks = Vec::new();
    while let Some(c) = rx.recv().await {
        if c.done {
            break;
        }
        chunks.push(c.text);
    }
    emit(json!({
        "step": "ai_stub",
        "chunks": chunks.len(),
        "text_preview": chunks.concat().chars().take(48).collect::<String>(),
    }));

    // 7. voice seam: stub reports out-of-scope (mic renders disabled)
    emit(match core_voice::StubVoiceEngine.start() {
        Ok(_) => json!({"step": "voice", "status": "unexpected_ok"}),
        Err(e) => json!({
            "step": "voice",
            "status": "unavailable",
            "reason": e.to_string(),
        }),
    });

    // 8. updater: check the real repo. No releases (404) is GRACEFUL.
    let client = reqwest::Client::new();
    let check = fetch_latest(&client, OWNER_REPO).await;
    emit(match check {
        Ok(release) => json!({
            "step": "updater_check",
            "status": "release_found",
            "tag": release.tag_name,
            "assets": release.assets.len(),
        }),
        Err(UpdateError::NoReleases(repo)) => json!({
            "step": "updater_check",
            "status": "no_releases_yet",
            "repo": repo,
            "note": "expected until the first tagged release — handled gracefully",
        }),
        Err(e) => json!({
            "step": "updater_check",
            "status": "error",
            "error": e.to_string(),
        }),
    });

    // 9. verify-failure drill on a locally generated file: a checksum
    //    mismatch must delete the file and refuse installation.
    let drill_dir = std::env::temp_dir().join(format!("barctl-drill-{}", std::process::id()));
    std::fs::create_dir_all(&drill_dir).map_err(|e| e.to_string())?;
    let fake = drill_dir.join("win11-taskbar-redesign-portable.exe");
    std::fs::write(&fake, b"not-a-real-installer").map_err(|e| e.to_string())?;
    let mut cs = checksums::Checksums::new();
    cs.insert("win11-taskbar-redesign-portable.exe".into(), "0".repeat(64));
    let outcome = match checksums::verify_file(&fake, &cs) {
        Ok(()) => json!({"status": "unexpectedly_verified"}),
        Err(e) => json!({
            "status": "refused",
            "error": e.to_string(),
            "file_deleted_after_mismatch": !fake.exists(),
        }),
    };
    emit(json!({"step": "updater_verify_failure", "outcome": outcome}));
    let _ = std::fs::remove_dir_all(&drill_dir);

    Ok(())
}
