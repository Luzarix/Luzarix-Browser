//! What the service knows about profiles beyond their files: who created them (persisted in `owners.json`), their
//! run status, and the clients seen.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use lb_api::methods::profiles::info::RunStatus;
use lb_profile_schema::{ProfileId, Timestamp};
use lb_store::atomic_write::{is_json, read_with_fallback, write_atomic};
use lb_store::error::StoreResult;

use crate::holds::{Hold, Refusal, Runs, Use, locked};

/// Runtime knowledge about profiles and clients.
#[derive(Debug)]
pub struct Registry {
    owners_file: PathBuf,
    owners: Mutex<BTreeMap<String, String>>,
    runs: Arc<Mutex<Runs>>,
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
            runs: Arc::default(),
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
        let known = locked(&self.runs).status.get(id).copied();
        known.unwrap_or(RunStatus::Stopped)
    }

    /// Sets the run status of a profile. `problem`: why it does not run; it stays until the next start.
    pub fn set_status(&self, id: &ProfileId, status: RunStatus, problem: Option<&str>) {
        locked(&self.runs).set(id, status, problem);
    }

    /// Why the last start of a profile failed, or why it stopped on its own.
    pub fn problem(&self, id: &ProfileId) -> Option<String> {
        locked(&self.runs).problems.get(id).cloned()
    }

    /// Marks a profile as starting; refused while it runs or its files are in use.
    pub fn begin(&self, id: &ProfileId) -> Result<(), Refusal> {
        locked(&self.runs).begin(id)
    }

    /// Takes the files of a stopped profile: it does not start until the hold is dropped.
    pub fn hold(&self, id: &ProfileId, how: Use) -> Result<Hold, Refusal> {
        Hold::take(&self.runs, id, how)
    }

    /// Whether an export, a copy, an update or a removal uses the files of a profile now.
    pub fn in_use(&self, id: &ProfileId) -> bool {
        locked(&self.runs).in_use(id)
    }

    /// Profiles that are starting, running or stopping.
    pub fn active(&self) -> Vec<ProfileId> {
        self.having(crate::convert::is_active)
    }

    /// Profiles whose recorded status is `status` (profiles never started are not recorded: they are stopped).
    pub fn with_status(&self, status: RunStatus) -> Vec<ProfileId> {
        self.having(|known| known == status)
    }

    fn having(&self, wanted: impl Fn(RunStatus) -> bool) -> Vec<ProfileId> {
        locked(&self.runs)
            .status
            .iter()
            .filter(|(_, status)| wanted(**status))
            .map(|(id, _)| *id)
            .collect()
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
