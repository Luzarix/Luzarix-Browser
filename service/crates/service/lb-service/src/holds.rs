//! Who uses the files of a profile. An engine uses them while the profile runs; an export or a clone reads them, a
//! hand-over, an update from a transfer file or a removal changes them. The two exclude each other under one lock: a
//! transfer file never holds two moments of a profile, and a profile that is being handed over does not start here.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use lb_api::methods::profiles::info::RunStatus;
use lb_api::{ErrorKind, ErrorObject};
use lb_profile_schema::ProfileId;

use crate::convert::is_active;
use crate::errors::error;

/// What an operation does with the files of a stopped profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    /// Reads them; others may read them too.
    Read,
    /// Replaces, removes or hands them over; alone.
    Change,
}

/// Why the files are not free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The profile runs.
    Runs,
    /// Another operation uses the files.
    InUse,
}

impl Refusal {
    /// The API error; `stop_first` is the message for a profile that runs.
    pub fn told(self, stop_first: impl Into<String>) -> ErrorObject {
        match self {
            Refusal::Runs => error(ErrorKind::InvalidState, stop_first),
            Refusal::InUse => error(
                ErrorKind::Busy,
                "the profile is being exported, copied, updated or removed; try again when that is done",
            ),
        }
    }
}

/// Run states and holds, changed together.
#[derive(Debug, Default)]
pub(crate) struct Runs {
    pub(crate) status: BTreeMap<ProfileId, RunStatus>,
    /// Why profiles do not run.
    pub(crate) problems: BTreeMap<ProfileId, String>,
    /// Readers of the files, or None for the one who changes them.
    held: BTreeMap<ProfileId, Option<u32>>,
}

impl Runs {
    /// Whether an operation uses the files.
    pub(crate) fn in_use(&self, id: &ProfileId) -> bool {
        self.held.contains_key(id)
    }

    /// Sets the status; a problem stays until the next start.
    pub(crate) fn set(&mut self, id: &ProfileId, status: RunStatus, problem: Option<&str>) {
        self.status.insert(*id, status);
        if let Some(problem) = problem {
            self.problems.insert(*id, problem.to_string());
        } else if status == RunStatus::Starting {
            self.problems.remove(id);
        }
    }

    /// Marks the profile as starting when it neither runs nor has its files in use.
    pub(crate) fn begin(&mut self, id: &ProfileId) -> Result<(), Refusal> {
        self.free(id)?;
        if self.in_use(id) {
            return Err(Refusal::InUse);
        }
        self.status.insert(*id, RunStatus::Starting);
        Ok(())
    }

    fn free(&self, id: &ProfileId) -> Result<(), Refusal> {
        match self.status.get(id) {
            Some(status) if is_active(*status) => Err(Refusal::Runs),
            _ => Ok(()),
        }
    }

    fn take(&mut self, id: &ProfileId, how: Use) -> Result<(), Refusal> {
        self.free(id)?;
        let readers = match (self.held.get(id), how) {
            (None, Use::Read) => Some(1),
            (None, Use::Change) => None,
            (Some(Some(readers)), Use::Read) => Some(readers + 1),
            (Some(_), _) => return Err(Refusal::InUse),
        };
        self.held.insert(*id, readers);
        Ok(())
    }

    fn give_back(&mut self, id: &ProfileId) {
        match self.held.get_mut(id) {
            Some(Some(readers)) if *readers > 1 => *readers -= 1,
            _ => {
                self.held.remove(id);
            }
        }
    }
}

/// The lock, also after a panic of somebody who held it: the maps are whole after every step.
pub(crate) fn locked(runs: &Mutex<Runs>) -> MutexGuard<'_, Runs> {
    runs.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The files of a stopped profile, in use until this is dropped.
#[derive(Debug)]
pub struct Hold {
    runs: Arc<Mutex<Runs>>,
    /// The profile.
    pub id: ProfileId,
}

impl Hold {
    pub(crate) fn take(runs: &Arc<Mutex<Runs>>, id: &ProfileId, how: Use) -> Result<Hold, Refusal> {
        locked(runs).take(id, how)?;
        Ok(Hold {
            runs: runs.clone(),
            id: *id,
        })
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        locked(&self.runs).give_back(&self.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> ProfileId {
        ProfileId(uuid::Uuid::from_u128(7))
    }

    #[test]
    fn a_profile_starts_only_when_nobody_uses_its_files() {
        let runs = Arc::new(Mutex::new(Runs::default()));
        let first = Hold::take(&runs, &id(), Use::Read).expect("read");
        let second = Hold::take(&runs, &id(), Use::Read).expect("read by two");
        assert_eq!(locked(&runs).begin(&id()), Err(Refusal::InUse));
        drop(first);
        assert_eq!(locked(&runs).begin(&id()), Err(Refusal::InUse));
        drop(second);
        assert_eq!(locked(&runs).begin(&id()), Ok(()));
        assert_eq!(locked(&runs).begin(&id()), Err(Refusal::Runs));
        let refused = Hold::take(&runs, &id(), Use::Read).err();
        assert_eq!(refused, Some(Refusal::Runs));
    }

    #[test]
    fn who_changes_the_files_is_alone() {
        let runs = Arc::new(Mutex::new(Runs::default()));
        let reader = Hold::take(&runs, &id(), Use::Read).expect("read");
        let refused = Hold::take(&runs, &id(), Use::Change).err();
        assert_eq!(refused, Some(Refusal::InUse));
        drop(reader);
        let change = Hold::take(&runs, &id(), Use::Change).expect("change");
        for how in [Use::Read, Use::Change] {
            let refused = Hold::take(&runs, &id(), how).err();
            assert_eq!(refused, Some(Refusal::InUse));
        }
        drop(change);
        assert!(!locked(&runs).in_use(&id()));
    }
}
