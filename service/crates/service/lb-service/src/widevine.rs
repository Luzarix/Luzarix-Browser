//! Widevine for the engines (plan §16.4). While the `widevine` setting is on (the default) the service keeps Google's
//! module up to date — the first check at the start when it has none, else a minute after it, then once a day, retried
//! every hour while it has none — and puts it into each host's folder before the host starts; while it is off hosts get none and the
//! downloaded module is removed. The first profile of a new installation asks for the module at once and waits for it
//! a little: a computer whose first session has no Widevine and whose second has it looks like another computer.
//! A failed download only leaves profiles without protected media.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use lb_engine_store::component::ComponentStore;
use lb_engine_store::widevine::{self, Installed};

use crate::components::{CHECK_INTERVAL, Rounds, requester};
use crate::service::Service;

/// How long the first host waits for the module's download (about 10 MB).
const FIRST_MODULE: Duration = Duration::from_secs(20);

/// The module's folder and the rounds of its loop.
#[derive(Debug)]
pub struct Widevine {
    store: ComponentStore,
    rounds: Rounds,
}

impl Widevine {
    /// The module kept in `folder` (`StoreLayout::widevine`).
    pub fn new(folder: PathBuf) -> Widevine {
        Widevine {
            store: widevine::store(folder),
            rounds: Rounds::default(),
        }
    }

    /// Runs the loop's next round now (the setting changed, an engine was installed).
    pub fn wake(&self) {
        self.rounds.wake();
    }
}

fn given(service: &Service) -> Option<Installed> {
    service
        .settings()
        .widevine
        .then(|| service.widevine.store.installed())
        .flatten()
}

/// The version the engines get now.
pub fn version(service: &Service) -> Option<String> {
    given(service).map(|installed| installed.version)
}

/// Before a host starts: the module in its folder, or none while the setting is off.
pub(crate) async fn prepare_host(service: &Service, host_data: &Path) {
    if service.settings().widevine && service.widevine.store.installed().is_none() {
        let rounds = &service.widevine.rounds;
        rounds.fetch_now("the Widevine module", FIRST_MODULE).await;
    }
    if let Err(error) = widevine::place(given(service).as_ref(), host_data) {
        tracing::warn!(%error, "the Widevine module could not be given to an engine host");
    }
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    let service = service.as_ref();
    let own = &service.widevine;
    if own.store.installed().is_none() {
        own.wake();
    }
    own.rounds.run(|| round(service)).await;
}

/// One round: removes the module while the setting is off, else asks Google when a check is due. Returns whether
/// nothing went wrong.
async fn round(service: &Service) -> bool {
    let store = &service.widevine.store;
    if !service.settings().widevine {
        store.remove_others(None);
        return true;
    }
    let Some(requester) = requester(service) else {
        return true;
    };
    if !store.due(CHECK_INTERVAL) {
        return true;
    }
    match store.refresh(widevine::UPDATE_URL, &requester).await {
        Ok(Some(version)) => tracing::info!(%version, "Widevine module installed"),
        Ok(None) => {}
        Err(problem) => {
            tracing::warn!(%problem, "Widevine update check");
            return false;
        }
    }
    true
}
