//! Running profiles: one engine host per profile (the isolated mode), its background task, stop and kill.

pub(crate) mod cdp;
mod counters;
mod engine_choice;
mod engine_wait;
mod exit_measure;
mod exit_system;
pub(crate) mod exit_values;
mod exit_watch;
pub mod geo;
pub(crate) mod geo_database;
pub(crate) mod holdings;
mod host_events;
mod host_reports;
mod host_task;
pub(crate) mod in_use;
mod language_sets;
pub(crate) mod launch;
pub(crate) mod model;
mod model_sets;
pub(crate) mod network;
pub(crate) mod page_models;
pub mod pid_files;
pub(crate) mod pointers;
mod states;
pub(crate) mod stop;
pub(crate) mod streams;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use lb_api::ErrorKind;
use lb_api::methods::engines::choice::EngineChoice;
use lb_api::methods::profiles::info::{RunStatus, StartWait};
use lb_engine_link::EngineLink;
use lb_engine_store::{EngineInstall, EngineStore};
use lb_platform::process_group::ProcessGroup;
use lb_profile_schema::start::WindowMode;
use lb_profile_schema::{EngineVersion, ProfileId};
use lb_supervisor::RestartPolicy;
use tokio::sync::{Notify, watch};

use crate::errors::{ApiResult, error};
use crate::service::Service;

pub(crate) use network::TargetNames;

/// A profile whose host is starting or running.
#[derive(Debug)]
pub(crate) struct RunningHost {
    pub(crate) link: Option<EngineLink>,
    pub(crate) group: Option<ProcessGroup>,
    pub(crate) stopping: Arc<AtomicBool>,
    /// Told when the stop begins, for a start that waits.
    pub(crate) left: Arc<Notify>,
    /// The start waits for its engine.
    pub(crate) waits: bool,
    pub(crate) exited: watch::Receiver<bool>,
    pub(crate) engine: Option<EngineVersion>,
    /// Luzarix build number of the engine, when it is a release.
    pub(crate) build: Option<u32>,
    pub(crate) started_by: String,
    /// The gateway listener and route of the run (ended with it).
    pub(crate) network: Option<network::HostNetwork>,
}

impl RunningHost {
    /// A start that has begun: on `install`, or waiting for one.
    fn begun(
        install: Option<&EngineInstall>,
        started_by: String,
        exited: watch::Receiver<bool>,
    ) -> RunningHost {
        RunningHost {
            link: None,
            group: None,
            stopping: Arc::new(AtomicBool::new(false)),
            left: Arc::default(),
            waits: install.is_none(),
            exited,
            engine: install.map(|i| i.version.clone()),
            build: install.and_then(|i| i.build),
            started_by,
            network: None,
        }
    }

    /// Lets the engine go before other programs, to its end.
    fn hurry(&self, id: &ProfileId) {
        if let Some(Err(problem)) = self.group.as_ref().map(ProcessGroup::hurry) {
            tracing::debug!(profile = %id.0, %problem, "the engine ends without hurry");
        }
    }
}

/// How a start was asked for.
#[derive(Debug, Clone)]
pub struct StartRequest {
    /// Window mode of the run.
    pub window_mode: Option<WindowMode>,
    /// Engine of the run.
    pub engine: EngineChoice,
    /// Client that asked.
    pub client: String,
}

/// The running profiles of the service.
#[derive(Debug)]
pub struct Runtime {
    pub(crate) hosts: Mutex<HashMap<ProfileId, RunningHost>>,
    pub(crate) policies: Mutex<HashMap<ProfileId, RestartPolicy>>,
    pub(crate) engines: EngineStore,
    /// The service is ending: no profile starts any more. Read and set under the lock of `hosts`.
    ending: AtomicBool,
}

impl Runtime {
    /// The runtime of a data folder's engines.
    pub fn new(engines: EngineStore) -> Runtime {
        Runtime {
            hosts: Mutex::default(),
            policies: Mutex::default(),
            engines,
            ending: AtomicBool::new(false),
        }
    }

    /// Lets no profile start from now on; returns those whose engines are starting or running.
    pub(crate) fn end(&self) -> Vec<ProfileId> {
        let hosts = self.hosts();
        self.ending.store(true, Ordering::SeqCst);
        hosts.keys().copied().collect()
    }

    /// The running hosts, locked.
    pub(crate) fn hosts(&self) -> std::sync::MutexGuard<'_, HashMap<ProfileId, RunningHost>> {
        self.hosts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Engine versions of the running profiles (one entry per profile).
    pub fn engines_in_use(&self) -> Vec<EngineVersion> {
        self.hosts()
            .values()
            .filter_map(|h| h.engine.clone())
            .collect()
    }

    /// How many profiles run on this build.
    pub(crate) fn running_on(&self, install: &EngineInstall) -> usize {
        let hosts = self.hosts();
        let on_it = |h: &&RunningHost| {
            h.engine.as_ref() == Some(&install.version) && h.build == install.build
        };
        hosts.values().filter(on_it).count()
    }

    /// The link of a running profile, for calls passed through to its engine. A profile whose stop has begun takes none:
    /// its data is being closed.
    pub fn link(&self, id: &ProfileId) -> ApiResult<EngineLink> {
        self.hosts()
            .get(id)
            .filter(|h| !h.stopping.load(Ordering::SeqCst))
            .and_then(|h| h.link.clone())
            .ok_or_else(|| error(ErrorKind::InvalidState, "the profile is not running"))
    }

    /// Engine version and starter of a running profile.
    pub fn describe(&self, id: &ProfileId) -> (Option<EngineVersion>, Option<String>) {
        self.hosts().get(id).map_or((None, None), |h| {
            (h.engine.clone(), Some(h.started_by.clone()))
        })
    }

    /// What a start waits for.
    pub(crate) fn waiting_for(&self, id: &ProfileId) -> Option<StartWait> {
        let hosts = self.hosts();
        hosts
            .get(id)
            .is_some_and(|h| h.waits)
            .then_some(StartWait::Engine)
    }

    /// Whether the profile's stop has begun.
    pub(crate) fn is_stopping(&self, id: &ProfileId) -> bool {
        let hosts = self.hosts();
        hosts
            .get(id)
            .is_some_and(|h| h.stopping.load(Ordering::SeqCst))
    }

    /// Ends the host of a profile at once (its process group).
    pub fn kill(&self, id: &ProfileId) -> Option<watch::Receiver<bool>> {
        let mut hosts = self.hosts();
        let host = hosts.get_mut(id)?;
        host.stopping.store(true, Ordering::SeqCst);
        host.left.notify_one();
        host.hurry(id);
        drop(host.group.take());
        Some(host.exited.clone())
    }
}

/// Starts a profile: checks, marks it `starting` and hands the rest to a background task.
pub fn start(service: &Arc<Service>, id: ProfileId, request: StartRequest) -> ApiResult<()> {
    let install = engine_choice::engine_or_wait(service, &id, &request.engine)?;
    let (profile, _) = service
        .profiles
        .get(&id)
        .map_err(crate::errors::from_store)?;
    let way = network::way(service, &profile)?;
    {
        let mut hosts = service.runtime.hosts();
        if service.runtime.ending.load(Ordering::SeqCst) {
            return Err(error(ErrorKind::InvalidState, "the service is ending"));
        }
        if hosts.contains_key(&id) {
            return Err(error(
                ErrorKind::InvalidState,
                "the profile is already running",
            ));
        }
        service
            .registry
            .begin(&id)
            .map_err(|refusal| refusal.told("the profile is stopping"))?;
        let (sender, exited) = watch::channel(false);
        let host = RunningHost::begun(install.as_ref(), request.client.clone(), exited);
        hosts.insert(id, host);
        let run = host_task::Run {
            request,
            install,
            way,
        };
        match &run.install {
            Some(install) => {
                let engine = Some(install.version.clone());
                states::announce(service, &id, RunStatus::Starting, engine, None);
            }
            None => states::announce_waiting(service, &id),
        }
        tokio::spawn(host_task::run(service.clone(), id, run, sender));
    }
    Ok(())
}
