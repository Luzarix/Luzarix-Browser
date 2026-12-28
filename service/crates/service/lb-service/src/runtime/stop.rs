//! A clean stop of a running profile: the continuity digest, the context closed with a flush, the host asked to
//! exit, and killed when it is late. `profiles.stop` and a host whose user closed the last window both end this way.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use lb_api::methods::profiles::info::RunStatus;
use lb_control::contexts::{ContextCloseParams, ContextTarget, ContextsClose, ContextsCompact};
use lb_control::host::{HostShutdown, ShutdownParams};
use lb_engine_link::EngineLink;
use lb_profile_schema::ProfileId;
use tokio::sync::watch;
use tokio::time::{Instant, timeout, timeout_at};

use crate::runtime::states::announce;
use crate::service::Service;
use crate::transfer::continuity::save_digest;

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

/// Stops the profile's host and waits for its exit; all of it takes at most `timeout_ms`, then the host is killed.
pub(crate) async fn stop(service: &Arc<Service>, id: &ProfileId, timeout_ms: u32) {
    let begun = begin(service, id);
    service.pointers.forget(id);
    service.page_models.forget(id);
    service.cdp.close(id);
    let Some((link, mut exited)) = begun else {
        return;
    };
    let end = Instant::now() + Duration::from_millis(u64::from(timeout_ms));
    if let Some(link) = link {
        let _ = timeout_at(end, close(service, id, &link, timeout_ms)).await;
    }
    let late = timeout_at(end, exited.wait_for(|done| *done))
        .await
        .is_err();
    if late && let Some(mut killed) = service.runtime.kill(id) {
        let _ = killed.wait_for(|done| *done).await;
    }
}

/// Marks a profile as stopping: its pages take no calls from now on, and its engine goes before other programs, so that
/// it ends in time on a busy computer too. Gives the link of its engine, unless that is still starting, and a receiver
/// that turns `true` on its exit; nothing when the profile does not run.
fn begin(service: &Service, id: &ProfileId) -> Option<(Option<EngineLink>, watch::Receiver<bool>)> {
    let hosts = service.runtime.hosts();
    let host = hosts.get(id)?;
    if !host.stopping.swap(true, Ordering::SeqCst) {
        announce(service, id, RunStatus::Stopping, host.engine.clone(), None);
        host.left.notify_one();
        host.hurry(id);
    }
    Some((host.link.clone(), host.exited.clone()))
}

/// The databases compacted and the continuity digest (a third of the time at most for each: the flush matters more),
/// the context, the host.
async fn close(service: &Service, id: &ProfileId, link: &EngineLink, timeout_ms: u32) {
    let share = Duration::from_millis(u64::from(timeout_ms / 3));
    let _ = timeout(share, compact(id, link)).await;
    let _ = timeout(share, save_digest(service, id, link)).await;
    let context = ContextCloseParams {
        profile: *id,
        flush: true,
    };
    let _ = link.call::<ContextsClose>(&context).await;
    let shutdown = ShutdownParams { timeout_ms };
    let _ = link.call::<HostShutdown>(&shutdown).await;
}

/// LevelDB of a stopped profile holds current records only (`docs/reference/transfer.md`): only the engine can compact it, and
/// only while it has the databases open.
async fn compact(id: &ProfileId, link: &EngineLink) {
    match link
        .call::<ContextsCompact>(&ContextTarget { profile: *id })
        .await
    {
        Ok(size) => tracing::debug!(
            profile = %id.0,
            before = size.before_bytes,
            after = size.after_bytes,
            "databases compacted"
        ),
        Err(error) => {
            tracing::debug!(profile = %id.0, error = error.message, "databases not compacted");
        }
    }
}
