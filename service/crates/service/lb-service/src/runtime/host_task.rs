//! The background task of a running profile: launch, open the context, forward events, watch the exit.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use lb_api::events::profile::ProfileStateChanged;
use lb_api::methods::profiles::info::RunStatus;
use lb_control::contexts::ContextsOpen;
use lb_engine_link::EngineEvent;
use lb_engine_store::EngineInstall;
use lb_launcher::{Host, LaunchSpec};
use lb_profile_schema::start::WindowMode;
use lb_profile_schema::{ProfileId, Timestamp};
use tokio::sync::{mpsc, watch};

use super::{StartRequest, geo, model, network, pid_files};
use crate::service::Service;

/// What a run needs besides the profile: how it was asked for, its engine and its way out.
#[derive(Debug)]
pub(crate) struct Run {
    pub(crate) request: StartRequest,
    pub(crate) install: EngineInstall,
    pub(crate) way: lb_gateway::Way,
}

/// Environment variables passed from the service to its hosts (the fake engine's switches, for tests).
const PASSED_PREFIX: &str = "LB_FAKE_ENGINE_";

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

/// Engine arguments every host gets. From an elevated service Chromium would relaunch itself de-elevated through the
/// shell and lose the environment that carries the `lbc/1` channel (spike A-04, ADR 0004).
const ENGINE_ARGS: &[&str] = &["--do-not-de-elevate", "--no-first-run"];

/// The launch of a host: its own user data folder keeps hosts apart (Chromium hands a start over to a running browser
/// of the same folder) and keeps the start profile Chrome loads before any context out of the profile. The window mode
/// is the host's: Chromium picks its screen and window classes at start.
fn spec(install: &EngineInstall, host_data: &Path, window_mode: WindowMode) -> LaunchSpec {
    let env = std::env::vars()
        .filter(|(name, _)| name.starts_with(PASSED_PREFIX))
        .collect();
    let mut args: Vec<String> = ENGINE_ARGS.iter().map(|arg| (*arg).to_string()).collect();
    args.push(format!("--user-data-dir={}", host_data.display()));
    args.push(match window_mode {
        WindowMode::Offscreen => "--luzarix-window=offscreen".to_string(),
        WindowMode::Visible => "--luzarix-window=visible".to_string(),
    });
    LaunchSpec {
        executable: install.executable.clone(),
        args,
        env,
        start_timeout: Duration::from_secs(60),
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
    let outcome = match bring_up(&service, &id, &request, &install, way).await {
        Ok(host) => watch_host(&service, &id, host).await,
        Err(problem) => Err(problem),
    };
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
    let network = network::open(service, id.0.to_string(), way).await?;
    let params =
        model::open_params(service, id, request, network.route()).map_err(|e| e.message)?;
    let host_data = service.layout.host_data(id);
    let host = lb_launcher::launch(&spec(install, &host_data, params.settings.window_mode))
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
    set_status(service, id, RunStatus::Running, None);
    forward_events(service.clone(), events);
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

fn publish(service: &Service, event: EngineEvent) {
    if !event.method.starts_with("host.") {
        service.events.publish_raw(&event.method, event.params);
    }
}

fn forward_events(service: Arc<Service>, mut events: mpsc::Receiver<EngineEvent>) {
    tokio::spawn(async move {
        while let Some(event) = events.recv().await {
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
