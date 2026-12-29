//! The lists Google keeps up to date for every Chrome, for the engines ([`lb_engine_store::chrome_lists`]): the keys
//! and logs certificates are held against, the certificates that were taken back, the sites that give out trust tokens.
//! The service asks for each — the first time at its start while one is missing, else a minute after it, then once a
//! day — and puts them into each host's folder before the host starts. No start waits for them: Chrome itself has none
//! in its first minutes.

use std::path::Path;
use std::sync::Arc;

use lb_engine_store::chrome_lists::Lists;
use lb_engine_store::component::UPDATE_URL;

use crate::components::{CHECK_INTERVAL, Rounds, requester};
use crate::service::Service;

/// The folders of the lists and the rounds of their loop.
#[derive(Debug)]
pub struct ChromeLists {
    lists: Lists,
    rounds: Rounds,
}

impl ChromeLists {
    /// The lists kept under `components` (`StoreLayout::components`).
    pub fn new(components: &Path) -> ChromeLists {
        ChromeLists {
            lists: Lists::new(components),
            rounds: Rounds::default(),
        }
    }

    /// Runs the loop's next round now (an engine was installed).
    pub(crate) fn wake(&self) {
        self.rounds.wake();
    }
}

/// Before a host starts: the lists in its folder.
pub(crate) fn prepare_host(service: &Service, host_data: &Path) {
    for (name, error) in service.chrome_lists.lists.place(host_data) {
        tracing::warn!(name, %error, "a list of Chrome's could not be given to an engine host");
    }
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    let service = service.as_ref();
    let own = &service.chrome_lists;
    if !own.lists.complete() {
        own.wake();
    }
    own.rounds.run(|| round(service)).await;
}

/// One round: asks Google for every list whose check is due. Returns whether nothing went wrong.
async fn round(service: &Service) -> bool {
    let Some(requester) = requester(service) else {
        return true;
    };
    let mut answered = true;
    for (list, store) in service.chrome_lists.lists.each() {
        if !store.due(CHECK_INTERVAL) {
            continue;
        }
        match store.refresh(UPDATE_URL, &requester).await {
            Ok(Some(version)) => tracing::info!(name = list.name, %version, "a list of Chrome's"),
            Ok(None) => {}
            Err(problem) => {
                tracing::warn!(name = list.name, %problem, "update check of a list of Chrome's");
                answered = false;
            }
        }
    }
    answered
}
