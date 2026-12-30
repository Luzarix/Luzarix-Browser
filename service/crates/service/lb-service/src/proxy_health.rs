//! Health of the proxies in use: every few minutes each proxy of a running profile is checked (a few at a time); a
//! change between working and failing is announced as `proxy.health` (by [`crate::proxy_checks`]).

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use lb_api::methods::profiles::info::RunStatus;
use lb_profile_schema::network::ProxyId;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::proxy_checks::check_listed;
use crate::service::Service;

/// Time between two rounds.
pub const INTERVAL: Duration = Duration::from_secs(300);

/// Checks running at once.
pub const PARALLEL: usize = 4;

/// The proxies of the running profiles.
pub fn in_use(service: &Service) -> BTreeSet<ProxyId> {
    service
        .profiles_with_status(RunStatus::Running)
        .iter()
        .filter_map(|id| service.profiles.get(id).ok())
        .filter_map(|(profile, _)| profile.network.route.proxy().copied())
        .collect()
}

/// One round: checks every proxy in use.
pub async fn round(service: &Arc<Service>) {
    let gate = Arc::new(Semaphore::new(PARALLEL));
    let mut checks = JoinSet::new();
    for proxy in in_use(service) {
        let (service, gate) = (service.clone(), gate.clone());
        checks.spawn(async move {
            let _turn = gate.acquire_owned().await;
            if let Err(problem) = check_listed(&service, &proxy, None).await {
                tracing::debug!(proxy = %proxy.0, "health check: {}", problem.message);
            }
        });
    }
    while checks.join_next().await.is_some() {}
}

/// Runs rounds until the service shuts down.
pub async fn run(service: Arc<Service>) {
    let mut shutdown = service.shutdown_requested();
    loop {
        tokio::select! {
            () = tokio::time::sleep(INTERVAL) => round(&service).await,
            _ = shutdown.changed() => return,
        }
    }
}
