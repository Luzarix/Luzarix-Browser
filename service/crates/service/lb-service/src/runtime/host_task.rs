//! The background task of a running profile: launch, open the context, watch the exit.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use lb_api::methods::profiles::info::RunStatus;
use lb_control::contexts::ContextsOpen;
use lb_engine_store::EngineInstall;
use lb_launcher::Host;
use lb_profile_schema::ProfileId;
use tokio::sync::watch;

use super::states::{announce_running, set_status};
use super::{
    StartRequest, WayOut, counters, engine_wait, exit_system, exit_values, exit_watch, host_events,
    in_use, launch, model, network, pid_files, tor_exit, tor_wait,
};
use crate::service::Service;

/// What a run needs besides the profile: how it was asked for, its engine and its way out.
#[derive(Debug)]
pub(crate) struct Run {
    pub(crate) request: StartRequest,
    /// None: the start waits for it.
    pub(crate) install: Option<EngineInstall>,
    pub(crate) way: WayOut,
}

/// Why a profile does not run.
enum Failure {
    /// Nothing was started: its proxy does not answer, or no engine came. Another start now would find the same.
    Unstarted(String),
    /// Everything else; the policy decides about another start.
    Engine(String),
}

impl From<String> for Failure {
    fn from(problem: String) -> Failure {
        Failure::Engine(problem)
    }
}

/// Runs a host from launch to exit, then restarts it when it crashed and the policy allows.
pub(crate) async fn run(
    service: Arc<Service>,
    id: ProfileId,
    run: Run,
    exited: watch::Sender<bool>,
) {
    let Run {
        request,
        install,
        way,
    } = run;
    let ready = match install {
        Some(install) => Ok((install, way)),
        None => engine_wait::until_there(&service, &id, &request).await,
    };
    let host = match ready {
        Ok((install, way)) => bring_up(&service, &id, &request, &install, way).await,
        Err(problem) => Err(Failure::Unstarted(problem)),
    };
    let outcome = match host {
        Ok(host) => watch_host(&service, &id, host)
            .await
            .map_err(Failure::Engine),
        Err(problem) => Err(problem),
    };
    service.cdp.close(&id);
    end_group(&service, &id).await;
    let stopping = service
        .runtime
        .hosts()
        .remove(&id)
        .is_some_and(|h| h.stopping.load(Ordering::SeqCst));
    match outcome {
        Ok(()) | Err(_) if stopping => set_status(&service, &id, RunStatus::Stopped, None),
        Ok(()) => set_status(&service, &id, RunStatus::Stopped, None),
        Err(Failure::Unstarted(problem)) => {
            set_status(&service, &id, RunStatus::Stopped, Some(problem));
        }
        Err(Failure::Engine(problem)) => crashed(&service, id, request, problem),
    }
    // After the status: who waited for the end may start the profile, export it or delete it right away.
    let _ = exited.send(true);
}

/// Ends the engine's other processes. The profile has stopped when they are gone: only then may its files be used
/// (started again, exported, copied, deleted).
async fn end_group(service: &Service, id: &ProfileId) {
    if let Some(host) = service.runtime.hosts().get_mut(id) {
        drop(host.group.take());
    }
    if let Err(problem) = in_use::until_free(&service.layout.user_data(id)).await {
        tracing::warn!(profile = %id.0, %problem, "after the engine ended");
    }
}

fn crashed(service: &Arc<Service>, id: ProfileId, request: StartRequest, problem: String) {
    set_status(service, &id, RunStatus::Crashed, Some(problem));
    let allowed = service
        .runtime
        .policies
        .lock()
        .map(|mut p| p.entry(id).or_default().allow(Instant::now()));
    if allowed.unwrap_or(false) {
        let _ = super::start(service, id, request);
    }
}

async fn bring_up(
    service: &Arc<Service>,
    id: &ProfileId,
    request: &StartRequest,
    install: &EngineInstall,
    way: WayOut,
) -> Result<Host, Failure> {
    let connected = tor_wait::until_connected(service, id, &way).await;
    connected.map_err(Failure::Unstarted)?;
    let pinned = exit_values::pin(service, id, &way).await;
    pinned.map_err(Failure::Unstarted)?;
    let openings = way.tor.as_ref().map(|tor| tor.openings());
    exit_system::compare(service, id, &way.way);
    let network = network::open(service, id, way).await?;
    crate::default_extension::prepare_profile(service, id).await;
    let params = model::open_params(service, id, request, &install.version, network.route())
        .map_err(|e| e.message)?;
    let host_data = service.layout.host_data(id);
    let language = params
        .model
        .languages
        .0
        .first()
        .map_or("en-US", |tag| tag.0.as_str());
    launch::prepare_host_folder(&host_data, language)
        .map_err(|e| format!("the host's folder could not be prepared: {e}"))?;
    crate::widevine::prepare_host(service, &host_data).await;
    in_use::until_free(&service.layout.user_data(id)).await?;
    crate::components::give_to_host(service, &host_data, &params.model.languages.0);
    let launch = launch::spec(install, &host_data, &params, network.environment());
    let host = lb_launcher::launch(&launch)
        .await
        .map_err(|e| format!("the engine did not start: {e}"))?;
    host.link
        .call::<ContextsOpen>(&params)
        .await
        .map_err(|e| format!("the engine refused the profile: {}", e.message))?;
    if params.settings.extension_changes.is_some() {
        lb_extensions::pending::clear(&service.layout.user_data(id));
    }
    if let Some(pid) = host.process.id() {
        let _ = pid_files::write(&service.layout, &host.id, pid, &install.executable);
    }
    exit_watch::start(service, id, network.token());
    tor_exit::watch(service, id, openings);
    if let Some(running) = service.runtime.hosts().get_mut(id) {
        running.link = Some(host.link.clone());
        running.network = Some(network);
    }
    Ok(host)
}

async fn watch_host(service: &Arc<Service>, id: &ProfileId, host: Host) -> Result<(), String> {
    let Host {
        id: host_id,
        mut process,
        group,
        events,
        ..
    } = host;
    let stopping = match service.runtime.hosts().get_mut(id) {
        Some(running) => {
            running.group = Some(group);
            if running.stopping.load(Ordering::SeqCst) {
                drop(running.group.take());
            }
            running.stopping.clone()
        }
        None => return Ok(()),
    };
    let started = Instant::now();
    counters::started(service, id);
    let mut events = events;
    while let Ok(event) = events.try_recv() {
        host_events::publish(service, id, event);
    }
    open_cdp(service, id).await;
    announce_running(service, id);
    host_events::forward(service.clone(), *id, events);
    first_start_check(service, id);
    let status = process.wait().await;
    pid_files::remove(&service.layout, &host_id);
    counters::stopped(service, id, started.elapsed());
    if stopping.load(Ordering::SeqCst) {
        return Ok(());
    }
    let code = status.ok().and_then(|s| s.code());
    Err(format!("the engine host exited on its own (code {code:?})"))
}

/// Opens the DevTools endpoint of a profile whose settings ask for it (`automation.cdp`).
async fn open_cdp(service: &Arc<Service>, id: &ProfileId) {
    let wanted = service
        .profiles
        .get(id)
        .is_ok_and(|(profile, _)| profile.automation.cdp);
    if wanted {
        let _ = super::cdp::open(service, id).await;
    }
}

/// After an import, the first run compares the profile with the sender's digest.
fn first_start_check(service: &Arc<Service>, id: &ProfileId) {
    if !crate::transfer::continuity::pending(service, id) {
        return;
    }
    let (service, id) = (service.clone(), *id);
    tokio::spawn(async move {
        if let Ok(link) = service.runtime.link(&id) {
            crate::transfer::continuity::check_first_start(&service, &id, &link).await;
        }
    });
}
