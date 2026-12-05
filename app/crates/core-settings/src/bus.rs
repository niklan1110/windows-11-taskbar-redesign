//! Change bus: `apply()` saves new settings and broadcasts which sections
//! changed, so open windows re-read and re-apply live (F7).

use std::sync::Mutex;

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use crate::model::Settings;
use crate::store::{SettingsError, SettingsStore};

/// The sections of `settings.json`, one per §3.6 group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Theme,
    Bar,
    Tray,
    Search,
    Ai,
    Updates,
    Hotkeys,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsChanged {
    pub changed: Vec<Section>,
}

/// Fan-out of [`SettingsChanged`] to any number of subscribers.
#[derive(Default)]
pub struct ChangeBus {
    senders: Mutex<Vec<UnboundedSender<SettingsChanged>>>,
}

impl ChangeBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// New subscriber queue. Dropped receivers are pruned on the next
    /// broadcast.
    pub fn subscribe(&self) -> UnboundedReceiver<SettingsChanged> {
        let (tx, rx) = unbounded_channel();
        self.senders
            .lock()
            .expect("change bus lock poisoned")
            .push(tx);
        rx
    }

    /// Persist `next` through `store` and broadcast the changed sections.
    /// Returns the settings as stored.
    pub fn apply(&self, store: &SettingsStore, next: Settings) -> Result<Settings, SettingsError> {
        let changed = diff_sections(&store.load()?, &next);
        store.save(&next)?;
        if !changed.is_empty() {
            self.broadcast(SettingsChanged { changed });
        }
        Ok(next)
    }

    pub fn broadcast(&self, event: SettingsChanged) {
        if let Ok(mut senders) = self.senders.lock() {
            senders.retain(|tx| tx.send(event.clone()).is_ok());
        }
    }

    pub fn subscriber_count(&self) -> usize {
        self.senders.lock().map(|s| s.len()).unwrap_or_default()
    }
}

fn diff_sections(old: &Settings, new: &Settings) -> Vec<Section> {
    let mut changed = Vec::new();
    if old.theme != new.theme {
        changed.push(Section::Theme);
    }
    if old.bar != new.bar {
        changed.push(Section::Bar);
    }
    if old.tray != new.tray {
        changed.push(Section::Tray);
    }
    if old.search != new.search {
        changed.push(Section::Search);
    }
    if old.ai != new.ai {
        changed.push(Section::Ai);
    }
    if old.updates != new.updates {
        changed.push(Section::Updates);
    }
    if old.hotkeys != new.hotkeys {
        changed.push(Section::Hotkeys);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{BarPosition, ThemeSettings};

    fn temp_store(tag: &str) -> SettingsStore {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("w11tr-bus-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        SettingsStore::new(dir)
    }

    #[tokio::test]
    async fn apply_saves_and_broadcasts_changed_sections() {
        let store = temp_store("apply");
        let bus = ChangeBus::new();
        let mut rx1 = bus.subscribe();
        let mut rx2 = bus.subscribe();

        let mut s = Settings::default();
        s.bar.position = BarPosition::Top;
        bus.apply(&store, s.clone()).unwrap();

        for rx in [&mut rx1, &mut rx2] {
            let ev = rx.recv().await.expect("event broadcast");
            assert_eq!(ev.changed, vec![Section::Bar]);
        }
        assert_eq!(store.load().unwrap(), s);

        // an unchanged apply notifies nothing
        bus.apply(&store, s.clone()).unwrap();
        assert!(rx1.try_recv().is_err());

        fs_cleanup(&store);
    }

    #[tokio::test]
    async fn dropped_subscribers_are_pruned() {
        let store = temp_store("prune");
        let bus = ChangeBus::new();
        let rx = bus.subscribe();
        assert_eq!(bus.subscriber_count(), 1);
        drop(rx);
        let s = Settings {
            theme: ThemeSettings {
                variant: "chrome-bloom-alt".into(),
            },
            ..Settings::default()
        };
        bus.apply(&store, s).unwrap();
        assert_eq!(bus.subscriber_count(), 0);
        fs_cleanup(&store);
    }

    fn fs_cleanup(store: &SettingsStore) {
        let _ = std::fs::remove_dir_all(store.dir());
    }
}
