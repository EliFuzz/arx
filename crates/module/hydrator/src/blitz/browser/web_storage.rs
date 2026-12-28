use serde_json::json;
use std::collections::{BTreeMap, HashMap};
use std::mem::take;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::Sender;
use tokio::sync::mpsc::error::TrySendError;

const QUOTA_CHARACTERS: usize = 5 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::blitz) enum Area {
    Local,
    Session,
}

impl Area {
    pub(in crate::blitz) fn from_index(index: u32) -> Self {
        if index == 0 { Self::Local } else { Self::Session }
    }
}

pub(in crate::blitz) struct QuotaExceeded;

#[derive(Default)]
struct Entries {
    items: BTreeMap<String, String>,
    used_characters: usize,
}

pub(in crate::blitz) struct Source {
    pub(in crate::blitz) inbox: Sender<String>,
    pub(in crate::blitz) url: String,
}

#[derive(Default)]
pub(in crate::blitz) struct OriginStorage {
    areas: Mutex<[Entries; 2]>,
    listeners: Mutex<Vec<Sender<String>>>,
}

#[derive(Default)]
pub(in crate::blitz) struct WebStorage {
    origins: Mutex<HashMap<String, Arc<OriginStorage>>>,
}

fn entry_characters(key: &str, value: &str) -> usize {
    key.encode_utf16().count() + value.encode_utf16().count()
}

impl WebStorage {
    pub(in crate::blitz) fn origin(&self, origin: &str) -> Arc<OriginStorage> {
        let mut origins = self.origins.lock().expect("web storage origins lock");
        Arc::clone(origins.entry(origin.to_owned()).or_default())
    }
}

impl OriginStorage {
    pub(in crate::blitz) fn subscribe(&self, inbox: Sender<String>) {
        self.listeners.lock().expect("web storage listeners lock").push(inbox);
    }

    pub(in crate::blitz) fn length(&self, area: Area) -> usize {
        self.read(area, |entries| entries.items.len())
    }

    pub(in crate::blitz) fn key(&self, area: Area, index: usize) -> Option<String> {
        self.read(area, |entries| entries.items.keys().nth(index).cloned())
    }

    pub(in crate::blitz) fn get(&self, area: Area, key: &str) -> Option<String> {
        self.read(area, |entries| entries.items.get(key).cloned())
    }

    pub(in crate::blitz) fn set(
        &self,
        area: Area,
        key: &str,
        value: &str,
        source: &Source,
    ) -> Result<(), QuotaExceeded> {
        let previous = {
            let mut areas = self.areas.lock().expect("web storage areas lock");
            let entries = &mut areas[area as usize];
            let previous = entries.items.get(key).cloned();
            if previous.as_deref() == Some(value) {
                return Ok(());
            }
            let retained = entries.used_characters
                - previous.as_deref().map(|old| entry_characters(key, old)).unwrap_or(0);
            let used_characters = retained + entry_characters(key, value);
            if used_characters > QUOTA_CHARACTERS {
                return Err(QuotaExceeded);
            }
            entries.items.insert(key.to_owned(), value.to_owned());
            entries.used_characters = used_characters;
            previous
        };
        self.announce(area, source, Some(key), previous.as_deref(), Some(value));
        Ok(())
    }

    pub(in crate::blitz) fn remove(&self, area: Area, key: &str, source: &Source) {
        let removed = self.write(area, |entries| {
            let removed = entries.items.remove(key);
            if let Some(value) = &removed {
                entries.used_characters -= entry_characters(key, value);
            }
            removed
        });
        if let Some(value) = removed {
            self.announce(area, source, Some(key), Some(&value), None);
        }
    }

    pub(in crate::blitz) fn clear(&self, area: Area, source: &Source) {
        let was_empty = self.write(area, |entries| take(entries).items.is_empty());
        if !was_empty {
            self.announce(area, source, None, None, None);
        }
    }

    fn read<T>(&self, area: Area, read: impl FnOnce(&Entries) -> T) -> T {
        read(&self.areas.lock().expect("web storage areas lock")[area as usize])
    }

    fn write<T>(&self, area: Area, write: impl FnOnce(&mut Entries) -> T) -> T {
        write(&mut self.areas.lock().expect("web storage areas lock")[area as usize])
    }

    fn announce(
        &self,
        area: Area,
        source: &Source,
        key: Option<&str>,
        old_value: Option<&str>,
        new_value: Option<&str>,
    ) {
        if area != Area::Local {
            return;
        }
        let detail =
            json!({ "key": key, "oldValue": old_value, "newValue": new_value, "url": source.url });
        let script = format!("__cfStorageEvent({detail})");
        self.listeners.lock().expect("web storage listeners lock").retain(|inbox| {
            inbox.same_channel(&source.inbox)
                || !matches!(inbox.try_send(script.clone()), Err(TrySendError::Closed(_)))
        });
    }
}
