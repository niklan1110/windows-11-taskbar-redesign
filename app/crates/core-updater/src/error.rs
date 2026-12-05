use thiserror::Error;

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("repo {0} has no releases yet")]
    NoReleases(String),
    #[error("github returned {0}")]
    Status(u16),
    #[error("invalid version string {0:?}")]
    BadVersion(String),
    #[error("release has no installable .exe asset")]
    AssetMissing,
    #[error(
        "release has no {0} asset — refusing to install an unverified file",
        crate::CHECKSUMS_ASSET
    )]
    ChecksumsMissing,
    #[error("no checksum entry for {0} in {CHECKSUMS}", CHECKSUMS = crate::CHECKSUMS_ASSET)]
    ChecksumMissing(String),
    #[error("checksum mismatch for {file}: expected {expected}, got {actual} — file deleted, nothing installed")]
    ChecksumMismatch {
        file: String,
        expected: String,
        actual: String,
    },
    #[error("install failed: {0}")]
    Install(String),
}
