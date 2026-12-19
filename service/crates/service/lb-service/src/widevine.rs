//! Widevine for the engines (plan §16.4). While the `widevine` setting is on (the default) the service keeps Google's
//! module up to date — the first check a minute after the start, then once a day, retried every hour while it has
//! none — and puts it into each host's folder before the host starts; while it is off hosts get none and the
//! downloaded module is removed. A failed download only leaves profiles without protected media.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use lb_engine_store::widevine::{self, Installed, Requester, WidevineStore};
use tokio::sync::Notify;

use crate::service::Service;

/// How often the service asks Google for a newer module.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// How often the loop looks whether a check is due.
const TICK: Duration = Duration::from_secs(60 * 60);

/// The module's folder and the wake-up of its loop.
#[derive(Debug)]
pub struct Widevine {
    store: WidevineStore,
    wake: Notify,
}

impl Widevine {
    /// The module kept in `folder` (`StoreLayout::widevine`).
    pub fn new(folder: PathBuf) -> Widevine {
        Widevine {
            store: WidevineStore::new(folder),
            wake: Notify::new(),
        }
    }

    /// Runs the loop's next round now (the setting changed).
    pub fn wake(&self) {
        self.wake.notify_one();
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
pub(crate) fn prepare_host(service: &Service, host_data: &Path) {
    if let Err(error) = widevine::place(given(service).as_ref(), host_data) {
        tracing::warn!(%error, "the Widevine module could not be given to an engine host");
    }
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    tokio::time::sleep(crate::updates::FIRST_CHECK).await;
    loop {
        round(&service).await;
        let _ = tokio::time::timeout(TICK, service.widevine.wake.notified()).await;
    }
}

/// One round: removes the module while the setting is off, else asks Google when a check is due.
pub async fn round(service: &Service) {
    let store = &service.widevine.store;
    if !service.settings().widevine {
        store.remove_others(None);
        return;
    }
    let Some(requester) = requester(service) else {
        return;
    };
    if !store.due(CHECK_INTERVAL) {
        return;
    }
    match store.refresh(widevine::UPDATE_URL, &requester).await {
        Ok(Some(version)) => tracing::info!(%version, "Widevine module installed"),
        Ok(None) => {}
        Err(problem) => tracing::warn!(%problem, "Widevine update check"),
    }
}

/// The request names the Chrome version of the newest installed engine, or of the one `LB_ENGINE_EXECUTABLE` names
/// (no engine yet: nothing to ask for).
fn requester(service: &Service) -> Option<Requester> {
    let named = std::env::var_os(lb_engine_store::EXECUTABLE_OVERRIDE).and_then(|executable| {
        let folder = PathBuf::from(executable).parent()?.to_path_buf();
        lb_engine_store::install::dev_version(&folder)
    });
    let chrome_version = service
        .runtime
        .engines
        .installs()
        .first()
        .map(|install| install.version.clone())
        .or(named)?
        .0;
    Some(Requester {
        chrome_version,
        os_build: lb_platform::host::os_build(),
    })
}
