//! The keys of the sites that give out Private State Tokens, for the engines ([`lb_engine_store::trust_tokens`]). The
//! service keeps Google's list up to date — the first check at the start when it has none, else a minute after it, then
//! once a day — and puts it into each host's folder before the host starts. No start waits for it: Chrome itself has
//! none in its first minutes.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use lb_engine_store::component::{ComponentStore, UPDATE_URL};
use lb_engine_store::trust_tokens;

use crate::components::{CHECK_INTERVAL, Rounds, requester};
use crate::service::Service;

/// The folder of the keys and the rounds of its loop.
#[derive(Debug)]
pub struct TrustTokens {
    store: ComponentStore,
    rounds: Rounds,
}

impl TrustTokens {
    /// The keys kept in `folder` (`StoreLayout::trust_tokens`).
    pub fn new(folder: PathBuf) -> TrustTokens {
        TrustTokens {
            store: trust_tokens::store(folder),
            rounds: Rounds::default(),
        }
    }

    /// Runs the loop's next round now (an engine was installed).
    pub(crate) fn wake(&self) {
        self.rounds.wake();
    }
}

/// Before a host starts: the keys in its folder.
pub(crate) fn prepare_host(service: &Service, host_data: &Path) {
    let installed = service.trust_tokens.store.installed();
    if let Err(error) = trust_tokens::place(installed.as_ref(), host_data) {
        tracing::warn!(%error, "the trust token keys could not be given to an engine host");
    }
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    let service = service.as_ref();
    let own = &service.trust_tokens;
    if own.store.installed().is_none() {
        own.wake();
    }
    own.rounds.run(|| round(service)).await;
}

/// One round: asks Google when a check is due. Returns whether nothing went wrong.
async fn round(service: &Service) -> bool {
    let store = &service.trust_tokens.store;
    let Some(requester) = requester(service) else {
        return true;
    };
    if !store.due(CHECK_INTERVAL) {
        return true;
    }
    match store.refresh(UPDATE_URL, &requester).await {
        Ok(Some(version)) => tracing::info!(%version, "trust token keys installed"),
        Ok(None) => {}
        Err(problem) => {
            tracing::warn!(%problem, "trust token keys update check");
            return false;
        }
    }
    true
}
