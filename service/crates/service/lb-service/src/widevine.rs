//! Widevine for the engines (plan §16.4). While the `widevine` setting is on (the default) the service keeps Google's
//! module up to date — the first check a minute after the start, then once a day, retried every hour while it has
//! none — and puts it into each host's folder before the host starts; while it is off hosts get none and the
//! downloaded module is removed. The first profile of a new installation asks for the module at once and waits for it
//! a little: a computer whose first session has no Widevine and whose second has it looks like another computer.
//! A failed download only leaves profiles without protected media.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use lb_engine_store::component::ComponentStore;
use lb_engine_store::widevine::{self, Installed};
use tokio::sync::{Notify, watch};

use crate::components::{CHECK_INTERVAL, TICK, requester};
use crate::service::Service;

/// How long the first host waits for the module's download (about 10 MB).
const FIRST_MODULE: Duration = Duration::from_secs(20);

/// What the loop has done so far.
#[derive(Debug, Clone, Copy, Default)]
struct Progress {
    /// The loop runs (it does in `lbd`; without it nobody would answer a wait).
    runs: bool,
    /// Rounds done.
    rounds: u64,
    /// The last round asked Google and got no answer or no module.
    failed: bool,
}

/// The module's folder, the wake-up of its loop and what the loop has done.
#[derive(Debug)]
pub struct Widevine {
    store: ComponentStore,
    wake: Notify,
    progress: watch::Sender<Progress>,
}

impl Widevine {
    /// The module kept in `folder` (`StoreLayout::widevine`).
    pub fn new(folder: PathBuf) -> Widevine {
        Widevine {
            store: widevine::store(folder),
            wake: Notify::new(),
            progress: watch::Sender::new(Progress::default()),
        }
    }

    /// Runs the loop's next round now (the setting changed).
    pub fn wake(&self) {
        self.wake.notify_one();
    }

    /// Has the module fetched now and waits for the end of that try. After a failed one nobody waits: the loop tries
    /// again by itself, and a computer without a way to Google must not hold up every start.
    async fn fetch_first(&self) {
        let mut progress = self.progress.subscribe();
        let before = *progress.borrow_and_update();
        if !before.runs || before.failed {
            return;
        }
        self.wake();
        let next = progress.wait_for(|now| now.rounds > before.rounds);
        if tokio::time::timeout(FIRST_MODULE, next).await.is_err() {
            tracing::warn!("the Widevine module is still on its way: this start goes without it");
        }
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
        service.widevine.fetch_first().await;
    }
    if let Err(error) = widevine::place(given(service).as_ref(), host_data) {
        tracing::warn!(%error, "the Widevine module could not be given to an engine host");
    }
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    let Widevine { wake, progress, .. } = &service.widevine;
    progress.send_modify(|now| now.runs = true);
    let mut pause = crate::updates::FIRST_CHECK;
    loop {
        let _ = tokio::time::timeout(pause, wake.notified()).await;
        let answered = round(&service).await;
        progress.send_modify(|now| {
            now.rounds += 1;
            now.failed = !answered;
        });
        pause = TICK;
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn widevine() -> Widevine {
        Widevine::new(PathBuf::from("no-such-folder"))
    }

    fn done(widevine: &Widevine, failed: bool) {
        widevine.progress.send_modify(|now| {
            now.rounds += 1;
            now.failed = failed;
        });
    }

    #[tokio::test(start_paused = true)]
    async fn the_first_host_waits_for_the_round_it_asked_for() {
        let widevine = Arc::new(widevine());
        widevine.progress.send_modify(|now| now.runs = true);
        let host = tokio::spawn({
            let widevine = widevine.clone();
            async move { widevine.fetch_first().await }
        });
        widevine.wake.notified().await;
        assert!(!host.is_finished(), "the module is on its way");
        done(&widevine, false);
        host.await.expect("the start goes on");
    }

    #[tokio::test(start_paused = true)]
    async fn nobody_waits_without_a_loop_after_a_failure_or_too_long() {
        let widevine = widevine();
        let start = tokio::time::Instant::now();
        widevine.fetch_first().await;
        widevine.progress.send_modify(|now| now.runs = true);
        done(&widevine, true);
        widevine.fetch_first().await;
        assert_eq!(start.elapsed(), Duration::ZERO);
        done(&widevine, false);
        widevine.fetch_first().await;
        assert_eq!(start.elapsed(), FIRST_MODULE);
    }
}
