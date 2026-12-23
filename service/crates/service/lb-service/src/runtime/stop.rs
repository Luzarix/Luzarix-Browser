//! A clean stop of a running profile: the continuity digest, the context closed with a flush, the host asked to
//! exit, and killed when it is late. `profiles.stop` and a host whose user closed the last window both end this way.

use std::sync::Arc;
use std::time::Duration;

use lb_control::contexts::{ContextCloseParams, ContextsClose};
use lb_control::host::{HostShutdown, ShutdownParams};
use lb_profile_schema::ProfileId;

use crate::service::Service;

/// How long an engine may take to write its data and exit, unless the caller says otherwise.
pub(crate) const PATIENCE_MS: u32 = 30_000;

/// Stops every profile, all at the same time, and lets none start any more: the service is about to end, and engines
/// that end with it lose the cookies of the last seconds and their session.
pub(crate) async fn stop_all(service: &Arc<Service>) {
    let mut stops = tokio::task::JoinSet::new();
    for id in service.runtime.end() {
        let service = service.clone();
        stops.spawn(async move { stop(&service, &id, PATIENCE_MS).await });
    }
    while stops.join_next().await.is_some() {}
}

/// Stops the profile's host and waits for its exit (at most `timeout_ms`, then it is killed).
pub(crate) async fn stop(service: &Arc<Service>, id: &ProfileId, timeout_ms: u32) {
    service.pointers.forget(id);
    let Some((link, mut exited)) = service.runtime.request_stop(id) else {
        return;
    };
    if let Some(link) = link {
        crate::transfer::continuity::save_digest(service, id, &link).await;
        let _ = link
            .call::<ContextsClose>(&ContextCloseParams {
                profile: *id,
                flush: true,
            })
            .await;
        let _ = link
            .call::<HostShutdown>(&ShutdownParams { timeout_ms })
            .await;
    }
    let wait = exited.wait_for(|done| *done);
    let late = tokio::time::timeout(Duration::from_millis(u64::from(timeout_ms)), wait)
        .await
        .is_err();
    if late && let Some(mut killed) = service.runtime.kill(id) {
        let _ = killed.wait_for(|done| *done).await;
    }
}
