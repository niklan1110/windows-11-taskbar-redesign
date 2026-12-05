//! The orchestrator: check → download → verify → install/stub (§3.5).
//! Every failure is a typed [`UpdateError`]; the verify step deletes the
//! file on mismatch, so this function can never return a file that failed
//! verification.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;

use crate::checksum::{parse_checksums, verify_file};
use crate::download::download_asset;
use crate::error::UpdateError;
use crate::install::{install, InstallOutcome, InstallStrategy};
use crate::release::{fetch_latest, is_newer, ReleaseInfo};

/// Progress reporting for the settings UI (and tests).
pub trait ProgressSink: Send + Sync {
    fn stage(&self, stage: &str);
    fn progress(&self, bytes_done: u64, bytes_total: u64);
}

/// A [`ProgressSink`] that records events — used by tests and the smoke run.
#[derive(Default)]
pub struct RecordingSink {
    events: Mutex<Vec<String>>,
}

impl RecordingSink {
    pub fn events(&self) -> Vec<String> {
        self.events.lock().expect("sink lock poisoned").clone()
    }
}

impl ProgressSink for RecordingSink {
    fn stage(&self, stage: &str) {
        self.events
            .lock()
            .expect("sink lock poisoned")
            .push(format!("stage:{stage}"));
    }

    fn progress(&self, bytes_done: u64, bytes_total: u64) {
        self.events
            .lock()
            .expect("sink lock poisoned")
            .push(format!("progress:{bytes_done}/{bytes_total}"));
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UpdateReport {
    /// Already on the newest published version.
    UpToDate { version: String },
    /// Downloaded + verified; `outcome` describes the install (or the
    /// off-platform "would install" stub).
    Ready {
        from: String,
        to: String,
        changelog: String,
        file: PathBuf,
        outcome: InstallOutcome,
    },
}

/// Full round-trip for the settings "Check for updates" button.
///
/// `repo` is `owner/repo` form, e.g. [`crate::OWNER_REPO`]. `dir` is the
/// update staging dir (`%LOCALAPPDATA%\updates\` on Windows).
pub async fn run_update(
    repo: &str,
    current_version: &str,
    dir: &Path,
    sink: &dyn ProgressSink,
) -> Result<UpdateReport, UpdateError> {
    let client = reqwest::Client::new();
    sink.stage("check");
    let release = fetch_latest(&client, repo).await?;
    run_update_from(&client, &release, current_version, dir, sink).await
}

/// The same flow with a pre-fetched release (network only for the asset
/// downloads) — the seam tests use.
pub async fn run_update_from(
    client: &reqwest::Client,
    release: &ReleaseInfo,
    current_version: &str,
    dir: &Path,
    sink: &dyn ProgressSink,
) -> Result<UpdateReport, UpdateError> {
    if !is_newer(&release.tag_name, current_version)? {
        return Ok(UpdateReport::UpToDate {
            version: current_version.to_string(),
        });
    }

    let asset = release.binary_asset().ok_or(UpdateError::AssetMissing)?;
    let checksums_asset = release
        .checksums_asset()
        .ok_or(UpdateError::ChecksumsMissing)?;

    sink.stage("download-checksums");
    let checksums_text = client
        .get(&checksums_asset.browser_download_url)
        .header(
            reqwest::header::USER_AGENT,
            "win11-taskbar-redesign-updater",
        )
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let checksums = parse_checksums(&checksums_text);

    let dest = dir.join(&asset.name);
    sink.stage("download");
    download_asset(client, &asset.browser_download_url, &dest, |done, total| {
        sink.progress(done, total)
    })
    .await?;

    // The gate: verify BEFORE anything executes; deletes the file on failure.
    sink.stage("verify");
    verify_file(&dest, &checksums)?;

    sink.stage("install");
    let outcome = install(InstallStrategy::PortableSwap, &dest, None)?;
    Ok(UpdateReport::Ready {
        from: current_version.to_string(),
        to: release.tag_name.clone(),
        changelog: release.body.clone(),
        file: dest,
        outcome,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::release::Asset;

    fn temp_dir(tag: &str) -> PathBuf {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("w11tr-update-{tag}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[tokio::test]
    async fn already_up_to_date_short_circuits_before_downloads() {
        let sink = RecordingSink::default();
        let release = ReleaseInfo {
            tag_name: "v0.1.0".into(),
            name: "x".into(),
            body: String::new(),
            assets: vec![Asset {
                name: "app-portable.exe".into(),
                size: 1,
                browser_download_url: "https://example.invalid/a.exe".into(),
            }],
        };
        let report = run_update_from(
            &reqwest::Client::new(),
            &release,
            "0.1.0",
            &temp_dir("uptodate"),
            &sink,
        )
        .await
        .unwrap();
        assert!(matches!(report, UpdateReport::UpToDate { version } if version == "0.1.0"));
        assert!(sink.events().is_empty(), "no work before the semver gate");
    }

    #[tokio::test]
    async fn missing_checksums_asset_refuses_to_run() {
        let release = ReleaseInfo {
            tag_name: "v9.9.9".into(),
            name: "x".into(),
            body: String::new(),
            assets: vec![Asset {
                name: "app-portable.exe".into(),
                size: 1,
                browser_download_url: "https://example.invalid/a.exe".into(),
            }],
        };
        let err = run_update_from(
            &reqwest::Client::new(),
            &release,
            "0.1.0",
            &temp_dir("nocs"),
            &RecordingSink::default(),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, UpdateError::ChecksumsMissing), "got {err}");
    }
}
