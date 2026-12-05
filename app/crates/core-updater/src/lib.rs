//! The update path (architecture.md §3.5) — the safety-critical one.
//!
//! Flow: check GitHub Releases → semver compare → stream the asset down with
//! progress → **verify SHA-256 against the release's `CHECKSUMS.txt` before
//! anything executes** (mismatch ⇒ delete the file + error, never install) →
//! install via portable swap or silent NSIS. Off Windows the install step
//! stops at a "would install" stub so the code path stays real and testable.
//!
//! Threat model (§3.5.6): HTTPS + checksum-from-the-same-release guards
//! corruption and casual CDN tampering; it does not defeat a
//! GitHub-compromise adversary — Azure Trusted Signing is the named
//! fast-follow (`_shared/constraints.md`).

pub mod checksum;
pub mod download;
pub mod error;
pub mod install;
pub mod release;
pub mod update;

pub use checksum::{parse_checksums, sha256_file, verify_file, Checksums};
pub use download::download_asset;
pub use error::UpdateError;
pub use install::{install, InstallOutcome, InstallStrategy, RestartHint};
pub use release::{fetch_latest, is_newer, Asset, ReleaseInfo};
pub use update::{run_update, run_update_from, ProgressSink, RecordingSink, UpdateReport};

/// The repo releases are published to (also the updater's only endpoint).
pub const OWNER_REPO: &str = "niklan1110/windows-11-taskbar-redesign";
/// Asset name of the per-release SHA-256 list.
pub const CHECKSUMS_ASSET: &str = "CHECKSUMS.txt";
