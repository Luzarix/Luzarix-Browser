//! Run statuses: kept in the registry and told to the clients.

use std::sync::atomic::Ordering;

use lb_api::events::profile::ProfileStateChanged;
use lb_api::methods::profiles::info::{RunStatus, StartWait};
use lb_profile_schema::{EngineVersion, ProfileId};

use crate::service::Service;

/// Sets and announces a run status.
pub(crate) fn set_status(
    service: &Service,
    id: &ProfileId,
    status: RunStatus,
    problem: Option<String>,
) {
    let engine = service.runtime.describe(id).0;
    announce(service, id, status, engine, problem);
}

/// The same with the engine at hand, for a caller that holds the lock of the hosts.
pub(crate) fn announce(
    service: &Service,
    id: &ProfileId,
    status: RunStatus,
    engine: Option<EngineVersion>,
    problem: Option<String>,
) {
    tell(service, id, status, None, engine, problem);
}

/// Says that the profile starts as soon as what it waits for is there.
pub(crate) fn announce_waiting(
    service: &Service,
    id: &ProfileId,
    wait: StartWait,
    engine: Option<EngineVersion>,
) {
    tell(service, id, RunStatus::Starting, Some(wait), engine, None);
}

fn tell(
    service: &Service,
    id: &ProfileId,
    status: RunStatus,
    waiting_for: Option<StartWait>,
    engine: Option<EngineVersion>,
    problem: Option<String>,
) {
    service.registry.set_status(id, status, problem.as_deref());
    service.events.publish(&ProfileStateChanged {
        id: *id,
        status,
        waiting_for,
        engine,
        error: problem,
        by: None,
    });
}

/// Says that the profile runs, unless its stop has begun while it started.
pub(super) fn announce_running(service: &Service, id: &ProfileId) {
    let hosts = service.runtime.hosts();
    if let Some(host) = hosts.get(id)
        && !host.stopping.load(Ordering::SeqCst)
    {
        announce(service, id, RunStatus::Running, host.engine.clone(), None);
    }
}
