//! The last page models each running profile's clients were given: `tracer.diff` tells the changes since one of them.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use lb_api::common::selectors::PageId;
use lb_api::methods::tracer::snapshot::SnapshotParams;
use lb_profile_schema::ProfileId;
use lb_tracer_model::PageModel;

/// Models kept for one profile.
const KEPT: usize = 8;
/// A model with more nodes is not kept.
const MOST_NODES: usize = 50_000;

/// A model a client was given, and how it was asked for.
#[derive(Debug, Clone)]
pub(crate) struct Given {
    pub(crate) page: PageId,
    pub(crate) params: SnapshotParams,
    pub(crate) model: Arc<PageModel>,
}

/// The models of the running profiles, the newest last.
#[derive(Debug, Default)]
pub(crate) struct PageModels {
    given: Mutex<HashMap<ProfileId, VecDeque<Given>>>,
}

impl PageModels {
    pub(crate) fn keep(&self, id: &ProfileId, given: Given) {
        if given.model.nodes.len() > MOST_NODES {
            return;
        }
        let mut all = self.lock();
        let models = all.entry(*id).or_default();
        models.push_back(given);
        while models.len() > KEPT {
            models.pop_front();
        }
    }

    /// The model of `page` at `revision`.
    pub(crate) fn find(&self, id: &ProfileId, page: &PageId, revision: u64) -> Option<Given> {
        let all = self.lock();
        let mut models = all.get(id)?.iter().rev();
        models
            .find(|given| given.page == *page && given.model.revision == revision)
            .cloned()
    }

    /// `page` shows another document or is gone: nothing continues from its models.
    pub(crate) fn forget_page(&self, id: &ProfileId, page: &str) {
        if let Some(models) = self.lock().get_mut(id) {
            models.retain(|given| given.page.0 != page);
        }
    }

    /// Forgets a profile that stopped.
    pub(crate) fn forget(&self, id: &ProfileId) {
        self.lock().remove(id);
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<ProfileId, VecDeque<Given>>> {
        self.given.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
