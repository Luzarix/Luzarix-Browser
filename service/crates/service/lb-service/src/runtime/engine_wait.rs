//! A start on a computer whose engine is still on its way: it waits for the installation, or begins it, and goes on by
//! itself. A stop ends the wait, not the installation.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use lb_api::methods::profiles::info::RunStatus;
use lb_engine_store::EngineInstall;
use lb_gateway::Way;
use lb_profile_schema::ProfileId;

use super::{engine_choice, network, states};
use crate::errors::from_store;
use crate::service::Service;
use crate::updates::arrival::first_engine;

/// The engine of a start that had none, and the way out as the profile's settings are by then.
pub(super) async fn until_there(
    service: &Arc<Service>,
    id: &ProfileId,
    request: &super::StartRequest,
) -> Result<(EngineInstall, Way), String> {
    let stopped = service.runtime.hosts().get(id).map(|h| h.left.clone());
    let stopped = stopped.ok_or("the profile does not start any more")?;
    let arrives = tokio::spawn(first_engine(service.clone()));
    let arrived = tokio::select! {
        ended = arrives => ended.map_err(|e| e.to_string())?,
        () = stopped.notified() => return Err("the profile was stopped".into()),
    };
    let install = engine_choice::engine_for(service, id, &request.engine)
        .map_err(|lacking| arrived.err().unwrap_or(lacking).message)?;
    let (profile, _) = service
        .profiles
        .get(id)
        .map_err(|e| from_store(e).message)?;
    let way = network::way(service, &profile).map_err(|e| e.message)?;
    goes_on(service, id, &install);
    Ok((install, way))
}

/// Tells that the wait is over, and on which engine the profile starts.
fn goes_on(service: &Service, id: &ProfileId, install: &EngineInstall) {
    let mut hosts = service.runtime.hosts();
    if let Some(host) = hosts.get_mut(id) {
        host.waits = false;
        host.engine = Some(install.version.clone());
        host.build = install.build;
        if !host.stopping.load(Ordering::SeqCst) {
            states::announce(service, id, RunStatus::Starting, host.engine.clone(), None);
        }
    }
}
