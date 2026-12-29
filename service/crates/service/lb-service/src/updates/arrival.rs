//! The installation of an engine as everybody sees it: where it stands, told with every change, and how it ended. The
//! first engine of a computer is installed once for all who wait for it.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use lb_api::ErrorObject;
use lb_api::methods::engines::install_state::{EngineInstallState, InstallStage};
use lb_api::methods::service::settings::UpdatePolicy;
use lb_engine_store::install::InstallStep;
use lb_engine_store::store::engines_managed;
use lb_engine_store::{UpdateError, UpdateProblem};
use lb_formats::engine_manifest::EngineManifest;

use super::install::{Wanted, fetch};
use crate::handlers::engines::from_install;
use crate::service::Service;

/// Where the installation stands.
#[derive(Debug, Default)]
pub(crate) struct Arrival {
    now: Mutex<EngineInstallState>,
    /// Installations that have ended since the service's start.
    ended: AtomicU64,
}

impl Arrival {
    fn now(&self) -> EngineInstallState {
        let now = self.now.lock();
        now.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Whether an engine is on its way.
    pub(crate) fn is_under_way(&self) -> bool {
        self.now().stage.is_under_way()
    }

    fn ended(&self) -> u64 {
        self.ended.load(Ordering::SeqCst)
    }
}

/// Whether this computer has no engine yet: a profile that is started waits for the first one.
pub(crate) fn missing(service: &Service) -> bool {
    engines_managed() && service.runtime.engines.installs().is_empty()
}

/// The state for the clients.
pub(crate) fn install_state(service: &Service) -> EngineInstallState {
    EngineInstallState {
        missing: missing(service),
        ..service.updates.arrival.now()
    }
}

/// Changes the state and tells it.
fn tell(service: &Service, change: impl FnOnce(&mut EngineInstallState)) {
    let now = service.updates.arrival.now.lock();
    let mut now = now.unwrap_or_else(PoisonError::into_inner);
    change(&mut now);
    service.events.publish(&*now);
}

/// One installation, from its beginning to its end. Dropped before its end (the client that asked is gone) it counts as
/// cancelled.
pub(super) struct Installation {
    service: Arc<Service>,
    running: bool,
}

impl Installation {
    pub(super) fn begin(service: &Arc<Service>) -> Installation {
        let missing = missing(service);
        tell(service, |now| {
            *now = EngineInstallState {
                stage: InstallStage::Checking,
                missing,
                ..EngineInstallState::default()
            }
        });
        Installation {
            service: service.clone(),
            running: true,
        }
    }

    /// The channel has it.
    pub(super) fn found(&self, manifest: &EngineManifest) {
        tell(&self.service, |now| {
            now.version = Some(manifest.version.clone());
            now.build = Some(manifest.build);
        });
    }

    pub(super) fn went_on(&self, step: InstallStep, done: u64, total: Option<u64>) {
        tell(&self.service, |now| {
            now.stage = match step {
                InstallStep::Download => InstallStage::Downloading,
                InstallStep::Unpack => InstallStage::Unpacking,
            };
            now.done_bytes = done;
            now.total_bytes = total;
        });
    }

    pub(super) fn end(mut self, problem: Option<&UpdateError>) {
        self.close(problem);
    }

    fn close(&mut self, problem: Option<&UpdateError>) {
        self.running = false;
        self.service
            .updates
            .arrival
            .ended
            .fetch_add(1, Ordering::SeqCst);
        let missing = missing(&self.service);
        tell(&self.service, |now| {
            now.missing = missing;
            now.stage = match (problem, now.stage) {
                (Some(_), _) => InstallStage::Failed,
                // It was there already.
                (None, InstallStage::Checking) => InstallStage::Idle,
                (None, _) => InstallStage::Installed,
            };
            now.error = problem.cloned().map(from_install);
        });
    }
}

impl Drop for Installation {
    fn drop(&mut self) {
        if self.running {
            let gone = "nobody waits for the engine any more";
            self.close(Some(&UpdateError::new(UpdateProblem::Cancelled, gone)));
        }
    }
}

/// Whether the service installs the first engine without being asked.
pub(super) fn wants_first(service: &Service) -> bool {
    missing(service)
        && service.settings().engine_updates == UpdatePolicy::Auto
        && service.updates.channel().is_ok()
}

/// Installs the first engine, or waits for the installation under way. All who wait share it: when it fails, it has
/// failed for each of them, and only the next one who asks begins another.
pub(crate) async fn first_engine(service: Arc<Service>) -> Result<(), ErrorObject> {
    let channel = service.updates.channel().map_err(from_install)?;
    let before = service.updates.arrival.ended();
    let _one_at_a_time = service.updates.installing.lock().await;
    if !missing(&service) {
        return Ok(());
    }
    let arrival = &service.updates.arrival;
    if arrival.ended() != before
        && let Some(problem) = arrival.now().error
    {
        return Err(problem);
    }
    let wanted = Wanted::Latest { used: None };
    let installed = fetch(&service, &channel, wanted).await;
    installed.map(drop).map_err(from_install)
}
