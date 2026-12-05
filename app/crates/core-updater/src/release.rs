//! GitHub Releases client: `GET /repos/{owner}/{repo}/releases/latest`.
//! No auth, no telemetry (§3.5.1).

use serde::Deserialize;

use crate::error::UpdateError;

const USER_AGENT: &str = "win11-taskbar-redesign-updater";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Asset {
    pub name: String,
    #[serde(default)]
    pub size: u64,
    pub browser_download_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

impl ReleaseInfo {
    /// The `CHECKSUMS.txt` asset, if published.
    pub fn checksums_asset(&self) -> Option<&Asset> {
        self.assets
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(crate::CHECKSUMS_ASSET))
    }

    /// The installable binary: prefer a "portable" `.exe`, else the first
    /// `.exe` (§3.5.2).
    pub fn binary_asset(&self) -> Option<&Asset> {
        let mut first: Option<&Asset> = None;
        for a in &self.assets {
            if !a.name.to_lowercase().ends_with(".exe") {
                continue;
            }
            if a.name.to_lowercase().contains("portable") {
                return Some(a);
            }
            first = first.or(Some(a));
        }
        first
    }
}

/// Fetch the latest release. A repo (or releases list) that does not exist
/// is a *graceful* outcome: [`UpdateError::NoReleases`].
pub async fn fetch_latest(
    client: &reqwest::Client,
    repo: &str,
) -> Result<ReleaseInfo, UpdateError> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let resp = client
        .get(&url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await?;
    match resp.status().as_u16() {
        404 => Err(UpdateError::NoReleases(repo.to_string())),
        s if (200..300).contains(&s) => Ok(resp.json::<ReleaseInfo>().await?),
        s => Err(UpdateError::Status(s)),
    }
}

/// `latest > current`, tolerating a leading `v`. Unparseable versions are an
/// error, not a silent false (§3.5.1: semver compare vs `CARGO_PKG_VERSION`).
pub fn is_newer(latest: &str, current: &str) -> Result<bool, UpdateError> {
    let parse = |v: &str| {
        semver::Version::parse(v.trim().trim_start_matches('v'))
            .map_err(|_| UpdateError::BadVersion(v.to_string()))
    };
    Ok(parse(latest)? > parse(current)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "tag_name": "v0.2.0",
        "name": "Chrome Bloom 0.2.0",
        "body": "Changes\n- amber running bars",
        "assets": [
          {"name": "CHECKSUMS.txt", "size": 256, "browser_download_url": "https://example.invalid/CHECKSUMS.txt"},
          {"name": "win11-taskbar-redesign_0.2.0_x64-setup.exe", "size": 1, "browser_download_url": "https://example.invalid/setup.exe"},
          {"name": "win11-taskbar-redesign-portable.exe", "size": 2, "browser_download_url": "https://example.invalid/portable.exe"},
          {"name": "source.zip", "size": 3, "browser_download_url": "https://example.invalid/src.zip"}
        ]
    }"#;

    #[test]
    fn parses_release_fixture() {
        let r: ReleaseInfo = serde_json::from_str(SAMPLE).unwrap();
        assert_eq!(r.tag_name, "v0.2.0");
        assert!(r.body.contains("amber"));
        assert_eq!(r.assets.len(), 4);
    }

    #[test]
    fn asset_selection() {
        let r: ReleaseInfo = serde_json::from_str(SAMPLE).unwrap();
        assert_eq!(r.checksums_asset().unwrap().name, "CHECKSUMS.txt");
        assert_eq!(
            r.binary_asset().unwrap().name,
            "win11-taskbar-redesign-portable.exe"
        );
        let no_portable: ReleaseInfo = serde_json::from_str(
            r#"{"tag_name":"v1","assets":[{"name":"setup.exe","browser_download_url":"u"}]}"#,
        )
        .unwrap();
        assert_eq!(no_portable.binary_asset().unwrap().name, "setup.exe");
        let none: ReleaseInfo = serde_json::from_str(r#"{"tag_name":"v1","assets":[]}"#).unwrap();
        assert!(none.binary_asset().is_none());
    }

    #[test]
    fn semver_comparison() {
        assert!(is_newer("v0.2.0", "0.1.0").unwrap());
        assert!(is_newer("0.2.0", "0.1.9").unwrap());
        assert!(!is_newer("0.1.0", "0.1.0").unwrap());
        assert!(!is_newer("0.0.9", "0.1.0").unwrap());
        assert!(is_newer("garbage", "0.1.0").is_err());
        assert!(is_newer("0.1.0", "not-a-version").is_err());
    }
}
