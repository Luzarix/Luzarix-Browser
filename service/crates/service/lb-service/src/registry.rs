//! What the service knows about profiles beyond their files: who created them (persisted in `owners.json`), their
//! run status, and the clients seen.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use lb_api::methods::profiles::info::RunStatus;
use lb_profile_schema::{ProfileId, Timestamp};
use lb_store::atomic_write::{is_json, read_with_fallback, write_atomic};
use lb_store::error::StoreResult;

/// Runtime knowledge about profiles and clients.
#[derive(Debug)]
pub struct Registry {
    owners_file: PathBuf,
    owners: Mutex<BTreeMap<String, String>>,
    status: Mutex<BTreeMap<ProfileId, RunStatus>>,
    clients: Mutex<BTreeMap<String, Timestamp>>,
}

impl Registry {
    /// Loads the creators from `owners_file`.
    pub fn open(owners_file: PathBuf) -> StoreResult<Registry> {
        let owners = read_with_fallback(&owners_file, is_json)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Ok(Registry {
            owners_file,
            owners: Mutex::new(owners),
            status: Mutex::new(BTreeMap::new()),
            clients: Mutex::new(BTreeMap::new()),
        })
    }

    /// The creator of a profile (`unknown` for profiles from before the registry).
    pub fn creator(&self, id: &ProfileId) -> String {
        self.owners
            .lock()
            .ok()
            .and_then(|o| o.get(&id.0.to_string()).cloned())
            .unwrap_or_else(|| "unknown".into())
    }

    /// Records (or, with `None`, forgets) the creator of a profile.
    pub fn set_creator(&self, id: &ProfileId, creator: Option<&str>) -> StoreResult<()> {
        let Ok(mut owners) = self.owners.lock() else {
            return Ok(());
        };
        match creator {
            Some(name) => owners.insert(id.0.to_string(), name.to_string()),
            None => owners.remove(&id.0.to_string()),
        };
        let bytes = serde_json::to_vec_pretty(&*owners).unwrap_or_default();
        Ok(write_atomic(&self.owners_file, &bytes)?)
    }

    /// Run status of a profile.
    pub fn status(&self, id: &ProfileId) -> RunStatus {
        self.status
            .lock()
            .ok()
            .and_then(|s| s.get(id).copied())
            .unwrap_or(RunStatus::Stopped)
    }

    /// Sets the run status of a profile.
    pub fn set_status(&self, id: &ProfileId, status: RunStatus) {
        if let Ok(mut map) = self.status.lock() {
            map.insert(*id, status);
        }
    }

    /// Profiles that are starting, running or stopping.
    pub fn active(&self) -> Vec<ProfileId> {
        self.status
            .lock()
            .map(|s| {
                s.iter()
                    .filter(|(_, v)| crate::convert::is_active(**v))
                    .map(|(k, _)| *k)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Profiles whose recorded status is `status` (profiles never started are not recorded: they are stopped).
    pub fn with_status(&self, status: RunStatus) -> Vec<ProfileId> {
        self.status
            .lock()
            .map(|s| {
                s.iter()
                    .filter(|(_, v)| **v == status)
                    .map(|(k, _)| *k)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Records a client and when it was first seen.
    pub fn seen(&self, client: &str, now: Timestamp) {
        if let Ok(mut clients) = self.clients.lock() {
            clients.entry(client.to_string()).or_insert(now);
        }
    }

    /// Clients seen since the start, with the time of first contact.
    pub fn clients(&self) -> Vec<(String, Timestamp)> {
        self.clients
            .lock()
            .map(|c| c.iter().map(|(k, v)| (k.clone(), *v)).collect())
            .unwrap_or_default()
    }
}
