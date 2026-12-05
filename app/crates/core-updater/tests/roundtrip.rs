//! Live round-trip against the real GitHub release v0.0.9 (updater test
//! release with a `win11-taskbar-redesign-portable-0.0.9.exe` asset and a
//! matching `CHECKSUMS.txt`). Ignored by default — these hit the network;
//! run with `cargo test -p core-updater -- --ignored --nocapture`.

use std::path::PathBuf;

use core_updater::{
    fetch_latest, parse_checksums, run_update, sha256_file, verify_file, UpdateError, UpdateReport,
    OWNER_REPO,
};

fn dir_for(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("w11tr-roundtrip-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[tokio::test]
#[ignore = "network: hits api.github.com"]
async fn round_trip_downloads_and_verifies_real_release() {
    let client = reqwest::Client::new();
    let expected_tag = fetch_latest(&client, OWNER_REPO).await.unwrap().tag_name;
    let sink = core_updater::RecordingSink::default();
    let report = run_update(OWNER_REPO, "0.0.8", &dir_for("ok"), &sink)
        .await
        .expect("round trip against the latest release must succeed");
    match report {
        UpdateReport::Ready {
            to, file, outcome, ..
        } => {
            assert_eq!(to, expected_tag);
            assert!(file.exists(), "verified asset must remain on disk");
            assert!(
                matches!(
                    outcome,
                    core_updater::InstallOutcome::Swapped { .. }
                        | core_updater::InstallOutcome::WouldInstall { .. }
                ),
                "install stub must report swapped/would_install on linux"
            );
            // The file on disk matches the release's CHECKSUMS.txt.
            let release = fetch_latest(&client, OWNER_REPO).await.unwrap();
            let cs = client
                .get(&release.checksums_asset().unwrap().browser_download_url)
                .header(
                    reqwest::header::USER_AGENT,
                    "win11-taskbar-redesign-updater",
                )
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap();
            verify_file(&file, &parse_checksums(&cs)).expect("disk file must verify");
        }
        other => panic!("expected Ready, got {other:?}"),
    }
    assert!(sink.events().contains(&"stage:verify".to_string()));
}

#[tokio::test]
#[ignore = "network: hits api.github.com"]
async fn uptodate_for_current_version() {
    let client = reqwest::Client::new();
    let latest = fetch_latest(&client, OWNER_REPO).await.unwrap().tag_name;
    let current = latest.trim_start_matches('v').to_string();
    let sink = core_updater::RecordingSink::default();
    let report = run_update(OWNER_REPO, &current, &dir_for("uptodate"), &sink)
        .await
        .unwrap();
    assert!(
        matches!(report, UpdateReport::UpToDate { .. }),
        "{report:?}"
    );
}

#[tokio::test]
#[ignore = "network: hits api.github.com"]
async fn tampered_file_is_refused_and_deleted() {
    let client = reqwest::Client::new();
    let release = fetch_latest(&client, OWNER_REPO).await.unwrap();
    let asset = release.binary_asset().unwrap();
    let cs_text = client
        .get(&release.checksums_asset().unwrap().browser_download_url)
        .header(
            reqwest::header::USER_AGENT,
            "win11-taskbar-redesign-updater",
        )
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let checksums = parse_checksums(&cs_text);

    let dir = dir_for("tamper");
    let dest = dir.join(&asset.name);
    core_updater::download_asset(&client, &asset.browser_download_url, &dest, |_, _| {})
        .await
        .unwrap();
    // Corrupt one byte, then the verifier must refuse and delete the file.
    let mut bytes = std::fs::read(&dest).unwrap();
    bytes[0] ^= 0xFF;
    std::fs::write(&dest, &bytes).unwrap();

    let err = verify_file(&dest, &checksums).expect_err("tampered file must not verify");
    assert!(
        matches!(err, UpdateError::ChecksumMismatch { .. }),
        "unexpected error: {err:?}"
    );
    assert!(!dest.exists(), "verifier must delete the bad file");

    // And a fresh, untouched download still hashes as published.
    let dest2 = dir.join("clean");
    core_updater::download_asset(&client, &asset.browser_download_url, &dest2, |_, _| {})
        .await
        .unwrap();
    let digest = sha256_file(&dest2).unwrap();
    assert_eq!(
        checksums.get(&asset.name).map(|s| s.as_str()),
        Some(digest.as_str())
    );
}
