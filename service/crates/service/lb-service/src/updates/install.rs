//! Installing engines for the API and the update policy: one install at a time, progress as events, old releases
//! pruned (the previous one stays for a rollback).

use std::collections::HashSet;
use std::sync::Arc;

use lb_api::events::engine::EngineInstallProgress;
use lb_api::methods::engines::info::EngineInfo;
use lb_engine_store::store::folder_size;
use lb_engine_store::{EngineInstall, UpdateError, UpdateProblem};
use lb_profile_schema::EngineVersion;

use crate::service::Service;

/// The API view of an install.
pub fn engine_info(service: &Service, install: &EngineInstall) -> EngineInfo {
    let running = service
        .runtime
        .engines_in_use()
        .into_iter()
        .filter(|v| *v == install.version)
        .count();
    EngineInfo {
        version: install.version.clone(),
        channel: install.channel,
        installed_at: install.installed_at.unwrap_or_else(super::now),
        size_bytes: if install.folder.as_os_str().is_empty() {
            0
        } else {
            folder_size(&install.folder)
        },
        running_profiles: u32::try_from(running).unwrap_or(u32::MAX),
    }
}

/// Installs the release `version` (or the newest one) from the channel.
pub async fn install_release(
    service: &Arc<Service>,
    version: Option<&EngineVersion>,
) -> Result<EngineInfo, UpdateError> {
    let channel = service.updates.channel()?;
    let _one_at_a_time = service.updates.installing.lock().await;
    let releases = channel.releases().await?;
    let manifest =
        lb_engine_store::channel::choose(&releases, crate::service::SERVICE_VERSION, version)
            .ok_or_else(|| {
                let what = version.map_or("release".to_string(), |v| format!("release {}", v.0));
                let refused = releases
                    .refused
                    .first()
                    .map(|r| format!(" (refused: {r})"))
                    .unwrap_or_default();
                let problem = if releases.refused.is_empty() {
                    UpdateProblem::NotFound
                } else {
                    UpdateProblem::Signature
                };
                UpdateError::new(
                    problem,
                    format!("the channel has no {what} for this computer and service{refused}"),
                )
            })?;
    let mut last_reported = 0u64;
    let events = service.events.clone();
    let reported = manifest.version.clone();
    let install = service
        .runtime
        .engines
        .install_release(&channel, manifest, move |done, total| {
            if done - last_reported >= 1 << 20 || Some(done) == total {
                last_reported = done;
                events.publish(&EngineInstallProgress {
                    version: reported.clone(),
                    done_bytes: done,
                    total_bytes: total,
                });
            }
        })
        .await?;
    let in_use: HashSet<EngineVersion> = service.runtime.engines_in_use().into_iter().collect();
    service.runtime.engines.prune(&in_use);
    crate::components::engine_installed(service);
    Ok(engine_info(service, &install))
}

/// Registers a local development build.
pub fn install_dev(
    service: &Service,
    build_dir: &std::path::Path,
) -> Result<EngineInfo, UpdateError> {
    let install = service.runtime.engines.install_dev(build_dir)?;
    crate::components::engine_installed(service);
    Ok(engine_info(service, &install))
}
