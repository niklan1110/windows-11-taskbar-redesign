//! Install strategies (§3.5.5).
//!
//! * `PortableSwap` — rename the running exe to `.old`, move the verified
//!   file into place, tell the caller to relaunch (`.old` is cleaned on next
//!   start).
//! * `NsisSilent` — run the verified installer with `/S`, then restart.
//!
//! Off Windows both strategies stop after staging the verified file and
//! return [`InstallOutcome::WouldInstall`] — the same code path, safely
//! inert, so the orchestrator is testable on Linux CI.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::UpdateError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallStrategy {
    PortableSwap,
    NsisSilent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RestartHint {
    /// Executable to relaunch once the swap/installer is done.
    pub relaunch: PathBuf,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InstallOutcome {
    /// Portable swap completed on Windows; caller should relaunch + exit.
    Swapped { restart_hint: RestartHint },
    /// NSIS `/S` process was spawned on Windows.
    InstallerLaunched { installer: PathBuf },
    /// Non-Windows dev box: file verified and staged, install not performed.
    WouldInstall {
        file: PathBuf,
        strategy: InstallStrategy,
        restart_hint: Option<RestartHint>,
        note: String,
    },
}

/// Install a **pre-verified** file. Callers must only reach this after
/// [`crate::verify_file`] succeeded.
pub fn install(
    strategy: InstallStrategy,
    file: &Path,
    current_exe: Option<&Path>,
) -> Result<InstallOutcome, UpdateError> {
    match strategy {
        InstallStrategy::PortableSwap => install_portable_swap(file, current_exe),
        InstallStrategy::NsisSilent => install_nsis_silent(file),
    }
}

fn target_exe(current_exe: Option<&Path>) -> Result<PathBuf, UpdateError> {
    current_exe
        .map(|p| p.to_path_buf())
        .or_else(|| std::env::current_exe().ok())
        .ok_or_else(|| UpdateError::Install("cannot determine current executable".into()))
}

fn install_portable_swap(
    file: &Path,
    current_exe: Option<&Path>,
) -> Result<InstallOutcome, UpdateError> {
    let target = target_exe(current_exe)?;
    if cfg!(windows) {
        // rename-execute trick: the running exe can be renamed, not deleted.
        let old = target.with_extension("old");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&target, &old)
            .map_err(|e| UpdateError::Install(format!("rename current exe: {e}")))?;
        std::fs::rename(file, &target)
            .map_err(|e| UpdateError::Install(format!("move new exe in: {e}")))?;
        Ok(InstallOutcome::Swapped {
            restart_hint: RestartHint {
                relaunch: target,
                note: "relaunch the new binary; *.old is cleaned on next start".into(),
            },
        })
    } else {
        Ok(InstallOutcome::WouldInstall {
            file: file.to_path_buf(),
            strategy: InstallStrategy::PortableSwap,
            restart_hint: Some(RestartHint {
                relaunch: target,
                note: "would rename current exe to .old and swap in the new one".into(),
            }),
            note: "non-windows dev box: verified file staged, swap skipped".into(),
        })
    }
}

fn install_nsis_silent(file: &Path) -> Result<InstallOutcome, UpdateError> {
    if cfg!(windows) {
        std::process::Command::new(file)
            .arg("/S")
            .spawn()
            .map_err(|e| UpdateError::Install(format!("spawn installer: {e}")))?;
        Ok(InstallOutcome::InstallerLaunched {
            installer: file.to_path_buf(),
        })
    } else {
        Ok(InstallOutcome::WouldInstall {
            file: file.to_path_buf(),
            strategy: InstallStrategy::NsisSilent,
            restart_hint: None,
            note: "non-windows dev box: verified installer staged, `/S` run skipped".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_windows_both_strategies_return_would_install() {
        let file = Path::new("/tmp/does-not-need-to-exist.exe");
        let out = install(InstallStrategy::PortableSwap, file, Some(file)).unwrap();
        match out {
            InstallOutcome::WouldInstall { strategy, .. } => {
                assert_eq!(strategy, InstallStrategy::PortableSwap)
            }
            other => panic!("expected WouldInstall, got {other:?}"),
        }
        let out = install(InstallStrategy::NsisSilent, file, None).unwrap();
        match out {
            InstallOutcome::WouldInstall { strategy, .. } => {
                assert_eq!(strategy, InstallStrategy::NsisSilent)
            }
            other => panic!("expected WouldInstall, got {other:?}"),
        }
    }
}
