//! Atomic JSON persistence for [`Settings`].
//!
//! Save order: serialize → write `settings.json.tmp` → copy the previous file
//! to `settings.json.bak` → rename tmp over the real file. A crash mid-write
//! can therefore never leave a truncated `settings.json` without a readable
//! `.bak` (architecture.md §3.6).

use std::fs;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::model::{Settings, SETTINGS_DIR_NAME, SETTINGS_FILE_NAME};

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("settings json invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("no config directory available")]
    NoConfigDir,
}

pub struct SettingsStore {
    dir: PathBuf,
}

impl SettingsStore {
    /// Store rooted at a caller-chosen directory (tests inject a temp dir).
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Default location: `<config dir>/win11-taskbar-redesign` (on Windows,
    /// `%APPDATA%\win11-taskbar-redesign`).
    pub fn default_dir() -> Result<PathBuf, SettingsError> {
        dirs::config_dir()
            .map(|d| d.join(SETTINGS_DIR_NAME))
            .ok_or(SettingsError::NoConfigDir)
    }

    pub fn with_default_dir() -> Result<Self, SettingsError> {
        Ok(Self::new(Self::default_dir()?))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(SETTINGS_FILE_NAME)
    }

    pub fn backup_path(&self) -> PathBuf {
        self.dir.join(format!("{SETTINGS_FILE_NAME}.bak"))
    }

    /// Load the file; a missing file yields defaults (first run).
    pub fn load(&self) -> Result<Settings, SettingsError> {
        match fs::read(self.path()) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(e.into()),
        }
    }

    /// Atomic save: `.tmp` → keep `.bak` of the previous file → rename.
    pub fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
        fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!("{SETTINGS_FILE_NAME}.tmp"));
        let json = serde_json::to_string_pretty(settings)?;
        fs::write(&tmp, json.as_bytes())?;

        let path = self.path();
        if path.exists() {
            fs::copy(&path, self.backup_path())?;
        }
        fs::rename(&tmp, &path)?;
        fs::File::open(&self.dir)?.sync_all()?;
        Ok(())
    }

    /// Restore the previous copy from `.bak` (used after a bad edit).
    pub fn restore_backup(&self) -> Result<Settings, SettingsError> {
        let bytes = fs::read(self.backup_path())?;
        let settings: Settings = serde_json::from_slice(&bytes)?;
        self.save(&settings)?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BarPosition;

    fn temp_store(tag: &str) -> SettingsStore {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("w11tr-settings-{tag}-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        SettingsStore::new(dir)
    }

    #[test]
    fn missing_file_loads_defaults() {
        let store = temp_store("missing");
        assert_eq!(store.load().unwrap(), Settings::default());
    }

    #[test]
    fn save_load_roundtrip() {
        let store = temp_store("roundtrip");
        let mut s = Settings::default();
        s.bar.position = BarPosition::Left;
        s.hotkeys.search = "Ctrl+Space".into();
        store.save(&s).unwrap();
        assert_eq!(store.load().unwrap(), s);
        fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn atomic_save_keeps_backup_of_previous() {
        let store = temp_store("bak");
        let mut v1 = Settings::default();
        v1.theme.variant = "variant-one".into();
        store.save(&v1).unwrap();

        let mut v2 = v1.clone();
        v2.theme.variant = "variant-two".into();
        store.save(&v2).unwrap();

        // live file is v2, .bak is v1, no .tmp residue
        assert_eq!(store.load().unwrap().theme.variant, "variant-two");
        let bak: Settings =
            serde_json::from_slice(&fs::read(store.backup_path()).unwrap()).unwrap();
        assert_eq!(bak.theme.variant, "variant-one");
        assert!(!store
            .dir()
            .join(format!("{SETTINGS_FILE_NAME}.tmp"))
            .exists());

        // restore brings v1 back
        store.restore_backup().unwrap();
        assert_eq!(store.load().unwrap().theme.variant, "variant-one");
        fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn corrupt_file_reports_json_error_not_panic() {
        let store = temp_store("corrupt");
        fs::create_dir_all(store.dir()).unwrap();
        fs::write(store.path(), b"{ not json").unwrap();
        assert!(matches!(store.load(), Err(SettingsError::Json(_))));
        fs::remove_dir_all(store.dir()).unwrap();
    }
}
