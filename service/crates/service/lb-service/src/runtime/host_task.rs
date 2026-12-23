//! The background task of a running profile: launch, open the context, forward events, watch the exit.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use lb_api::events::profile::ProfileStateChanged;
use lb_api::methods::profiles::info::RunStatus;
use lb_control::contexts::ContextsOpen;
use lb_engine_link::EngineEvent;
use lb_engine_store::EngineInstall;
use lb_launcher::Host;
use lb_profile_schema::{ProfileId, Timestamp};
use tokio::sync::{mpsc, watch};

use super::{StartRequest, geo, in_use, launch, model, network, pid_files};
use crate::service::Service;

/// What a run needs besides the profile: how it was asked for, its engine and its way out.
#[derive(Debug)]
pub(crate) struct Run {
    pub(crate) request: StartRequest,
    pub(crate) install: EngineInstall,
    pub(crate) way: lb_gateway::Way,
}

/// Sets and announces a run status.
pub(crate) fn set_status(
    service: &Service,
    id: &ProfileId,
    status: RunStatus,
    problem: Option<String>,
) {
    service.registry.set_status(id, status);
    let engine = service.runtime.describe(id).0;
    service.events.publish(&ProfileStateChanged {
        id: *id,
        status,
        engine,
        error: problem,
        by: None,
    });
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
    let outcome = match bring_up(&service, &id, &request, &install, way).await {
        Ok(host) => watch_host(&service, &id, host).await,
        Err(problem) => Err(problem),
    };
    service.cdp.close(&id);
    end_group(&service, &id).await;
    let stopping = service
        .runtime
        .hosts()
        .remove(&id)
        .is_some_and(|h| h.stopping.load(Ordering::SeqCst));
    let _ = exited.send(true);
    match outcome {
        Ok(()) | Err(_) if stopping => set_status(&service, &id, RunStatus::Stopped, None),
        Ok(()) => set_status(&service, &id, RunStatus::Stopped, None),
        Err(problem) => crashed(&service, id, request, problem),
    }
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
    way: lb_gateway::Way,
) -> Result<Host, String> {
    geo::pin(service, id, &way).await;
    let network = network::open(service, id, way).await?;
    let params =
        model::open_params(service, id, request, network.route()).map_err(|e| e.message)?;
    let host_data = service.layout.host_data(id);
    let language = params
        .model
        .languages
        .0
        .first()
        .map_or("en-US", |tag| tag.0.as_str());
    launch::prepare_host_folder(&host_data, language)
        .map_err(|e| format!("the host's folder could not be prepared: {e}"))?;
    crate::widevine::prepare_host(service, &host_data);
    in_use::until_free(&service.layout.user_data(id)).await?;
    crate::translation_models::prepare_host(service, &host_data, &params.model.languages.0);
    let launch = launch::spec(
        install,
        &host_data,
        params.settings.window_mode,
        network.environment(),
    );
    let host = lb_launcher::launch(&launch)
        .await
        .map_err(|e| format!("the engine did not start: {e}"))?;
    host.link
        .call::<ContextsOpen>(&params)
        .await
        .map_err(|e| format!("the engine refused the profile: {}", e.message))?;
    if let Some(pid) = host.process.id() {
        let _ = pid_files::write(&service.layout, &host.id, pid, &install.executable);
    }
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
    record_start(service, id);
    let mut events = events;
    while let Ok(event) = events.try_recv() {
        publish(service, event);
    }
    open_cdp(service, id).await;
    set_status(service, id, RunStatus::Running, None);
    forward_events(service.clone(), *id, events);
    first_start_check(service, id);
    let status = process.wait().await;
    pid_files::remove(&service.layout, &host_id);
    record_stop(service, id, started.elapsed());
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

fn publish(service: &Service, event: EngineEvent) {
    if event.method.starts_with("cdp.") {
        service.cdp.deliver(&event.method, event.params);
    } else if !event.method.starts_with("host.") {
        service.events.publish_raw(&event.method, event.params);
    }
}

/// Publishes the host's events; `host.windows_closed` (the user closed the profile's last window) stops the profile,
/// a page with another document has no models to continue from.
fn forward_events(service: Arc<Service>, id: ProfileId, mut events: mpsc::Receiver<EngineEvent>) {
    tokio::spawn(async move {
        while let Some(event) = events.recv().await {
            if event.method == "host.windows_closed" {
                let service = service.clone();
                tokio::spawn(async move { super::stop::stop(&service, &id, 30_000).await });
            }
            if matches!(event.method.as_str(), "page.navigated" | "page.closed") {
                let page = event.params["page"].as_str().unwrap_or_default();
                service.page_models.forget_page(&id, page);
            }
            publish(&service, event);
        }
    });
}

fn now() -> Timestamp {
    Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    )
}

fn record_start(service: &Service, id: &ProfileId) {
    if let Ok((_, mut state)) = service.profiles.get(id) {
        state.counters.starts += 1;
        state.counters.last_started_at = Some(now());
        if let Some(engine) = service.runtime.describe(id).0
            && state
                .highest_engine
                .as_ref()
                .is_none_or(|h| lb_engine_store::versions::older(h, &engine))
        {
            state.highest_engine = Some(engine);
        }
        let _ = service.profiles.write_state(&mut state);
    }
}

fn record_stop(service: &Service, id: &ProfileId, ran: Duration) {
    if let Ok((_, mut state)) = service.profiles.get(id) {
        state.counters.run_seconds += ran.as_secs();
        state.counters.last_stopped_at = Some(now());
        let _ = service.profiles.write_state(&mut state);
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
