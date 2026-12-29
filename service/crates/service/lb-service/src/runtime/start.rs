//! The beginning of a run.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use lb_api::ErrorKind;
use lb_api::methods::engines::choice::EngineChoice;
use lb_api::methods::profiles::info::{RunStatus, StartWait};
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::WindowMode;
use tokio::sync::watch;

use super::{RunningHost, engine_choice, host_task, states, way_out};
use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;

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

/// Starts a profile: checks, marks it `starting` and hands the rest to a background task.
pub fn start(service: &Arc<Service>, id: ProfileId, request: StartRequest) -> ApiResult<()> {
    let install = engine_choice::engine_or_wait(service, &id, &request.engine)?;
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    let way = way_out::of(service, &profile, &state)?;
    let mut hosts = service.runtime.hosts();
    if service.runtime.ending.load(Ordering::SeqCst) {
        return Err(error(ErrorKind::InvalidState, "the service is ending"));
    }
    if hosts.contains_key(&id) {
        let running = "the profile is already running";
        return Err(error(ErrorKind::InvalidState, running));
    }
    service
        .registry
        .begin(&id)
        .map_err(|refusal| refusal.told("the profile is stopping"))?;
    let (sender, exited) = watch::channel(false);
    let host = RunningHost::begun(install.as_ref(), request.client.clone(), exited);
    hosts.insert(id, host);
    match &install {
        Some(install) => {
            let engine = Some(install.version.clone());
            states::announce(service, &id, RunStatus::Starting, engine, None);
        }
        None => states::announce_waiting(service, &id, StartWait::Engine, None),
    }
    let run = host_task::Run {
        request,
        install,
        way,
    };
    tokio::spawn(host_task::run(service.clone(), id, run, sender));
    Ok(())
}
