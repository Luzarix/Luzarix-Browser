//! What the channel says now. The releases it took back are kept on the disk and told to the clients.

use std::sync::PoisonError;

use lb_api::events::engine::EngineWithdrawn;
use lb_engine_store::UpdateError;
use lb_engine_store::channel::ChannelReleases;
use lb_formats::engine_manifest::WithdrawnRelease;

use crate::service::Service;

/// Reads the channel.
pub(super) async fn read(service: &Service) -> Result<ChannelReleases, UpdateError> {
    let releases = service.updates.channel()?.releases().await?;
    note_withdrawn(service, &releases.withdrawn);
    Ok(releases)
}

/// Keeps the list of withdrawn releases; an installed one that is new on it is told once.
fn note_withdrawn(service: &Service, list: &[WithdrawnRelease]) {
    let engines = &service.runtime.engines;
    let withdrawing = &service.updates.withdrawing;
    let _one_at_a_time = withdrawing.lock().unwrap_or_else(PoisonError::into_inner);
    let added = engines.keep_withdrawn(list).unwrap_or_else(|problem| {
        tracing::warn!(%problem, "the list of withdrawn engines could not be kept");
        Vec::new()
    });
    let installs = engines.installs();
    let installed = |release: &WithdrawnRelease| {
        installs
            .iter()
            .any(|i| i.version == release.version && i.build == Some(release.build))
    };
    for release in added.into_iter().filter(installed) {
        tracing::warn!(version = %release.version.0, build = release.build, reason = release.reason, "engine withdrawn");
        service.events.publish(&EngineWithdrawn {
            version: release.version,
            build: release.build,
            reason: release.reason,
        });
    }
}
