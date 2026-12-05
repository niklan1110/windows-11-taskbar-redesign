//! API key storage. Keys never live in `settings.json` and are never logged
//! (F4). On Windows the credential path is the Windows Credential Manager via
//! the `keyring` crate; everything else gets the in-memory store.

use std::collections::HashMap;
use std::sync::Mutex;

/// Secret storage keyed by provider id.
pub trait KeyStore: Send + Sync {
    fn get(&self, provider_id: &str) -> Option<String>;
    fn set(&self, provider_id: &str, secret: &str) -> Result<(), String>;
    fn delete(&self, provider_id: &str) -> Result<(), String>;
}

/// Process-lifetime store; used on non-Windows dev boxes and in tests.
#[derive(Default)]
pub struct InMemoryKeyStore {
    map: Mutex<HashMap<String, String>>,
}

impl KeyStore for InMemoryKeyStore {
    fn get(&self, provider_id: &str) -> Option<String> {
        self.map.lock().ok()?.get(provider_id).cloned()
    }

    fn set(&self, provider_id: &str, secret: &str) -> Result<(), String> {
        self.map
            .lock()
            .map_err(|e| e.to_string())?
            .insert(provider_id.to_string(), secret.to_string());
        Ok(())
    }

    fn delete(&self, provider_id: &str) -> Result<(), String> {
        self.map
            .lock()
            .map_err(|e| e.to_string())?
            .remove(provider_id);
        Ok(())
    }
}

/// Windows Credential Manager-backed store (`keyring` windows-native backend).
#[cfg(target_os = "windows")]
pub struct WindowsCredentialKeyStore {
    service: String,
}

#[cfg(target_os = "windows")]
impl WindowsCredentialKeyStore {
    pub fn new() -> Self {
        Self {
            service: "win11-taskbar-redesign".into(),
        }
    }
}

#[cfg(target_os = "windows")]
impl Default for WindowsCredentialKeyStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "windows")]
impl KeyStore for WindowsCredentialKeyStore {
    fn get(&self, provider_id: &str) -> Option<String> {
        keyring::Entry::new(&self.service, provider_id)
            .ok()?
            .get_password()
            .ok()
    }

    fn set(&self, provider_id: &str, secret: &str) -> Result<(), String> {
        let entry = keyring::Entry::new(&self.service, provider_id).map_err(|e| e.to_string())?;
        entry.set_password(secret).map_err(|e| e.to_string())
    }

    fn delete(&self, provider_id: &str) -> Result<(), String> {
        let entry = keyring::Entry::new(&self.service, provider_id).map_err(|e| e.to_string())?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_roundtrip() {
        let ks = InMemoryKeyStore::default();
        assert_eq!(ks.get("p1"), None);
        ks.set("p1", "sk-test").unwrap();
        assert_eq!(ks.get("p1").as_deref(), Some("sk-test"));
        ks.delete("p1").unwrap();
        assert_eq!(ks.get("p1"), None);
        // deleting a missing entry is not an error
        ks.delete("p1").unwrap();
    }
}
