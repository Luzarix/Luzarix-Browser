//! A start through Tor before the program is connected to it: the profile waits and goes on by itself. A stop ends the
//! wait.

use std::sync::atomic::Ordering;

use lb_api::methods::profiles::info::{RunStatus, StartWait};
use lb_api::methods::tor::status::{TorProblem, TorStage};
use lb_profile_schema::ProfileId;
use lb_tor::TorWay;

use super::exit_values::warn;
use super::{WayOut, states};
use crate::service::Service;

/// Resolves when `way` can be used; at once unless it goes through Tor.
pub(super) async fn until_connected(
    service: &Service,
    id: &ProfileId,
    way: &WayOut,
) -> Result<(), String> {
    let Some(tor) = &way.tor else { return Ok(()) };
    if service.tor.state().stage == TorStage::Ready {
        return connected(service, id, tor).await;
    }
    let left = service.runtime.hosts().get(id).map(|h| h.left.clone());
    let left = left.ok_or("the profile does not start any more")?;
    told(service, id, Some(StartWait::Tor));
    tokio::select! {
        connected = connected(service, id, tor) => connected?,
        () = left.notified() => return Err("the profile was stopped".into()),
    }
    told(service, id, None);
    Ok(())
}

async fn connected(service: &Service, id: &ProfileId, tor: &TorWay) -> Result<(), String> {
    let Err(trouble) = tor.connected().await else {
        return Ok(());
    };
    let problem = match trouble.problem {
        TorProblem::Offline => "offline",
        TorProblem::Blocked => "blocked",
        TorProblem::Clock => "clock",
        TorProblem::Other => "other",
    };
    let args = [
        ("problem", problem.to_string()),
        ("detail", trouble.detail.clone()),
    ];
    warn(service, id, "network.tor_unavailable", args);
    Err(trouble.to_string())
}

/// Tells that the start waits, or goes on.
fn told(service: &Service, id: &ProfileId, wait: Option<StartWait>) {
    let mut hosts = service.runtime.hosts();
    let Some(host) = hosts.get_mut(id) else {
        return;
    };
    host.waits = wait;
    if host.stopping.load(Ordering::SeqCst) {
        return;
    }
    let engine = host.engine.clone();
    match wait {
        Some(wait) => states::announce_waiting(service, id, wait, engine),
        None => states::announce(service, id, RunStatus::Starting, engine, None),
    }
}
