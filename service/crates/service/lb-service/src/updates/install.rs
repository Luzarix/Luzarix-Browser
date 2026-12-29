//! Installing engines for the API and the update policy: one install at a time, progress as events, and the releases
//! no profile may need any more removed (one stays to go back to).

use std::collections::HashSet;
use std::sync::Arc;

use lb_api::events::engine::EngineInstallProgress;
use lb_api::methods::engines::choice::EngineChoice;
use lb_api::methods::engines::info::EngineInfo;
use lb_api::methods::engines::rollout::EngineWithdrawal;
use lb_engine_store::channel::{ChannelReleases, choose, choose_first};
use lb_engine_store::install::InstallStep;
use lb_engine_store::rollout::NoRelease;
use lb_engine_store::store::folder_size;
use lb_engine_store::withdrawn::entry;
use lb_engine_store::{EngineInstall, ReleaseChannel, Rollout, UpdateError, UpdateProblem};
use lb_formats::engine_manifest::EngineManifest;
use lb_profile_schema::EngineVersion;

use super::arrival::Installation;
use crate::service::{SERVICE_VERSION, Service};

/// The clients hear of an installation after so many bytes more.
const TOLD_BYTES: u64 = 1 << 20;

/// The installed engines for the API, newest first.
pub fn engine_infos(service: &Service) -> Vec<EngineInfo> {
    let installs = service.runtime.engines.installs();
    let rollout = super::rollout(service);
    let info = |install| engine_info(service, &rollout, &installs, install);
    installs.iter().map(info).collect()
}

/// One of the installed engines, as it is now.
fn installed(service: &Service, install: &EngineInstall) -> EngineInfo {
    let installs = service.runtime.engines.installs();
    engine_info(service, &super::rollout(service), &installs, install)
}

fn engine_info(
    service: &Service,
    rollout: &Rollout,
    installs: &[EngineInstall],
    install: &EngineInstall,
) -> EngineInfo {
    let withdrawn = entry(&rollout.withdrawn, &install.version, install.build);
    EngineInfo {
        version: install.version.clone(),
        build: install.build,
        channel: install.channel,
        installed_at: install.installed_at.unwrap_or_else(super::now),
        size_bytes: if install.folder.as_os_str().is_empty() {
            0
        } else {
            folder_size(&install.folder)
        },
        running_profiles: u32::try_from(service.runtime.running_on(install)).unwrap_or(u32::MAX),
        rollout: rollout.reach(installs, install),
        withdrawn: withdrawn.map(|release| EngineWithdrawal {
            reason: release.reason.clone(),
        }),
    }
}

/// Removes the engines no profile may need any more; those that run or that the settings name stay.
fn prune(service: &Service) {
    let mut in_use: HashSet<EngineVersion> = service.runtime.engines_in_use().into_iter().collect();
    if let EngineChoice::Version(named) = service.settings().default_engine {
        in_use.insert(named);
    }
    let removed = service
        .runtime
        .engines
        .prune(&super::rollout(service), &in_use);
    for version in removed {
        tracing::info!(version = %version.0, "an engine no profile needs any more was removed");
    }
}

/// [`prune`] between two installs.
pub async fn tidy(service: &Service) {
    let _one_at_a_time = service.updates.installing.lock().await;
    prune(service);
}

/// Why the channel has nothing to install: the release was taken back, refused, or is not there.
fn nothing_to_install(releases: &ChannelReleases, version: Option<&EngineVersion>) -> UpdateError {
    let taken_back = releases
        .withdrawn
        .iter()
        .find(|release| Some(&release.version) == version);
    if let Some(release) = taken_back {
        return UpdateError::new(
            UpdateProblem::NotFound,
            NoRelease::Withdrawn(release.clone()).to_string(),
        );
    }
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
}

/// The release an install asks for.
#[derive(Debug, Clone, Copy)]
pub enum Wanted<'a> {
    /// The newest build of this version.
    Version(&'a EngineVersion),
    /// The newest one. A computer without an engine takes the newest that has reached every profile, as all of its
    /// profiles will run on it; `used`: one that a profile which ran on this version may take.
    Latest {
        /// The highest version the profile ran on.
        used: Option<&'a EngineVersion>,
    },
}

/// The manifest of the release that is wanted, or why there is none.
fn wanted_manifest<'r>(
    service: &Service,
    releases: &'r ChannelReleases,
    wanted: Wanted<'_>,
) -> Result<&'r EngineManifest, UpdateError> {
    let first = service.runtime.engines.newest_usable().is_none();
    let (manifest, version) = match wanted {
        Wanted::Version(version) => {
            let named = choose(releases, SERVICE_VERSION, Some(version));
            (named, Some(version))
        }
        Wanted::Latest { used } if first => {
            let rollout = super::rollout(service);
            let manifest = choose_first(releases, SERVICE_VERSION, &rollout, used);
            (manifest, None)
        }
        Wanted::Latest { .. } => (choose(releases, SERVICE_VERSION, None), None),
    };
    manifest.ok_or_else(|| nothing_to_install(releases, version))
}

/// Installs a release from the channel.
pub async fn install_release(
    service: &Arc<Service>,
    wanted: Wanted<'_>,
) -> Result<EngineInfo, UpdateError> {
    let channel = service.updates.channel()?;
    let _one_at_a_time = service.updates.installing.lock().await;
    fetch(service, &channel, wanted).await
}

/// [`install_release`] for the one who holds `installing`: everybody sees how it goes.
pub(super) async fn fetch(
    service: &Arc<Service>,
    channel: &ReleaseChannel,
    wanted: Wanted<'_>,
) -> Result<EngineInfo, UpdateError> {
    let installation = Installation::begin(service);
    let result = bring(service, channel, wanted, &installation).await;
    installation.end(result.as_ref().err());
    let install = result?;
    prune(service);
    crate::components::engine_installed(service);
    Ok(installed(service, &install))
}

/// Downloads and unpacks the release that is wanted.
async fn bring(
    service: &Arc<Service>,
    channel: &ReleaseChannel,
    wanted: Wanted<'_>,
    installation: &Installation,
) -> Result<EngineInstall, UpdateError> {
    let releases = super::releases::read(service).await?;
    let manifest = wanted_manifest(service, &releases, wanted)?;
    installation.found(manifest);
    let mut told = (InstallStep::Unpack, 0);
    let progress = |step: InstallStep, done: u64, total: Option<u64>| {
        let (last_step, last_done) = told;
        if step == last_step && done.saturating_sub(last_done) < TOLD_BYTES && Some(done) != total {
            return;
        }
        told = (step, done);
        installation.went_on(step, done, total);
        if step == InstallStep::Download {
            service.events.publish(&EngineInstallProgress {
                version: manifest.version.clone(),
                done_bytes: done,
                total_bytes: total,
            });
        }
    };
    let stop = service.updates.download_stop();
    let engines = &service.runtime.engines;
    engines
        .install_release(channel, manifest, progress, stop)
        .await
}

/// Registers a local development build.
pub fn install_dev(
    service: &Service,
    build_dir: &std::path::Path,
) -> Result<EngineInfo, UpdateError> {
    let install = service.runtime.engines.install_dev(build_dir)?;
    crate::components::engine_installed(service);
    Ok(installed(service, &install))
}
