//! The releases the channel took back, kept in `<engines>/withdrawn.json`: they count without a network too.

use lb_api::methods::engines::info::EngineChannel;
use lb_formats::engine_manifest::WithdrawnRelease;
use lb_profile_schema::EngineVersion;
use lb_store::atomic_write::{is_json, read_with_fallback, write_atomic};
use serde::{Deserialize, Serialize};

use crate::error::UpdateError;
use crate::store::{EngineInstall, EngineStore};

const FILE: &str = "withdrawn.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Stored {
    withdrawn: Vec<WithdrawnRelease>,
}

/// What `list` says about a build; `None` when it was not taken back.
pub fn entry<'a>(
    list: &'a [WithdrawnRelease],
    version: &EngineVersion,
    build: Option<u32>,
) -> Option<&'a WithdrawnRelease> {
    list.iter()
        .find(|release| release.version == *version && Some(release.build) == build)
}

impl EngineStore {
    /// The releases that were taken back, as the channel said last.
    pub fn withdrawn(&self) -> Vec<WithdrawnRelease> {
        read_with_fallback(&self.root().join(FILE), is_json)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Stored>(&bytes).ok())
            .unwrap_or_default()
            .withdrawn
    }

    /// Keeps the list the channel has now in place of the last one; returns the releases that one did not name.
    pub fn keep_withdrawn(
        &self,
        list: &[WithdrawnRelease],
    ) -> Result<Vec<WithdrawnRelease>, UpdateError> {
        let before = self.withdrawn();
        if before == list {
            return Ok(Vec::new());
        }
        let stored = Stored {
            withdrawn: list.to_vec(),
        };
        let bytes = serde_json::to_vec_pretty(&stored).unwrap_or_default();
        write_atomic(&self.root().join(FILE), &bytes).map_err(|e| UpdateError::io(FILE, &e))?;
        let known = |release: &WithdrawnRelease| {
            entry(&before, &release.version, Some(release.build)).is_some()
        };
        Ok(list.iter().filter(|r| !known(r)).cloned().collect())
    }

    /// The newest installed release that was not taken back.
    pub fn newest_usable(&self) -> Option<EngineInstall> {
        let withdrawn = self.withdrawn();
        self.installs()
            .into_iter()
            .filter(|install| install.channel == EngineChannel::Release)
            .find(|install| entry(&withdrawn, &install.version, install.build).is_none())
    }
}
