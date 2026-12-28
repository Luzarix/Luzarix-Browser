//! Engine versions of the service: the release channel, installs one at a time, the update check that runs by the
//! `engine_updates` policy (`auto` installs, `notify` tells clients once per release, `off` never asks), and what
//! decides which release a profile gets.

pub(crate) mod arrival;
mod install;
mod releases;

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lb_api::methods::engines::check_updates::EngineUpdates;
use lb_api::methods::service::settings::UpdatePolicy;
use lb_engine_store::release_keys::{RELEASE_KEYS, channel_url};
use lb_engine_store::versions::engine_key;
use lb_engine_store::{ReleaseChannel, Rollout, UpdateError, UpdateProblem};
use lb_profile_schema::{EngineVersion, Timestamp};
use tokio::sync::oneshot;

pub use install::{Wanted, engine_infos, install_dev, install_release, tidy};

use crate::service::Service;

/// How often the service asks the channel.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

/// How soon a computer still without an engine asks again after a failure.
const FIRST_AGAIN: Duration = Duration::from_secs(5 * 60);

/// Detail of the error of a download that somebody ended.
pub(crate) const CANCELLED: &str = "cancelled";

/// Delay of the first check after the service starts.
pub const FIRST_CHECK: Duration = Duration::from_secs(60);

/// Update state of the service.
#[derive(Debug, Default)]
pub struct Updates {
    channel: Mutex<Option<ReleaseChannel>>,
    pub(crate) installing: tokio::sync::Mutex<()>,
    /// Where the installation under way stands, or how the last one ended.
    pub(crate) arrival: arrival::Arrival,
    /// Ends the download that runs now.
    stop_download: Mutex<Option<oneshot::Sender<()>>>,
    /// Held while the list of withdrawn releases is compared and kept.
    withdrawing: Mutex<()>,
    notified: Mutex<HashSet<(EngineVersion, Option<u32>)>>,
}

impl Updates {
    /// The channel built into this service (or named by `LB_ENGINE_CHANNEL`).
    pub fn from_build() -> Updates {
        let channel =
            channel_url().and_then(|url| ReleaseChannel::new(&url, RELEASE_KEYS.to_vec()).ok());
        Updates {
            channel: Mutex::new(channel),
            ..Updates::default()
        }
    }

    /// Replaces the channel (tests, mirrors with their own key).
    pub fn set_channel(&self, channel: Option<ReleaseChannel>) {
        if let Ok(mut current) = self.channel.lock() {
            *current = channel;
        }
    }

    /// The channel, when there is one.
    pub fn channel(&self) -> Result<ReleaseChannel, UpdateError> {
        self.channel
            .lock()
            .ok()
            .and_then(|c| c.clone())
            .ok_or_else(|| {
                UpdateError::new(
                    UpdateProblem::NoChannel,
                    "this build has no release channel",
                )
            })
    }

    /// What ends the next download when [`Updates::cancel_download`] is called; without a call it never completes.
    fn download_stop(&self) -> impl Future<Output = ()> + use<> {
        let (stop, stopped) = oneshot::channel();
        if let Ok(mut current) = self.stop_download.lock() {
            *current = Some(stop);
        }
        async move {
            if stopped.await.is_err() {
                std::future::pending::<()>().await;
            }
        }
    }

    /// Ends the download that runs now; false when none does (what has arrived is installed).
    pub fn cancel_download(&self) -> bool {
        let stop = self.stop_download.lock().ok().and_then(|mut s| s.take());
        stop.is_some_and(|stop| stop.send(()).is_ok())
    }

    fn first_notice(&self, version: &EngineVersion, build: Option<u32>) -> bool {
        self.notified
            .lock()
            .map(|mut seen| seen.insert((version.clone(), build)))
            .unwrap_or(false)
    }
}

fn now() -> Timestamp {
    Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    )
}

/// What decides which release a profile gets, as things are now.
pub(crate) fn rollout(service: &Service) -> Rollout {
    Rollout {
        withdrawn: service.runtime.engines.withdrawn(),
        pace: service.settings().engine_pace,
        now: time::OffsetDateTime::now_utc(),
    }
}

/// Asks the channel for the newest release this service may install.
pub async fn check(service: &Service) -> Result<EngineUpdates, UpdateError> {
    let releases = releases::read(service).await?;
    let installed = service.runtime.engines.newest_usable();
    let available =
        lb_engine_store::channel::choose(&releases, crate::service::SERVICE_VERSION, None);
    Ok(EngineUpdates {
        installed_build: installed.as_ref().and_then(|install| install.build),
        installed: installed.map(|install| install.version),
        available: available.map(|manifest| manifest.version.clone()),
        available_build: available.map(|manifest| manifest.build),
        checked_at: now(),
    })
}

/// One run of the update policy; returns the version it installed or announced.
pub async fn apply_policy(service: &Arc<Service>) -> Result<Option<EngineVersion>, UpdateError> {
    let policy = service.settings().engine_updates;
    if policy == UpdatePolicy::Off {
        return Ok(None);
    }
    let updates = check(service).await?;
    let Some(available) = updates.available else {
        return Ok(None);
    };
    let build = updates.available_build;
    let newer = updates.installed.as_ref().is_none_or(|installed| {
        engine_key(installed, updates.installed_build) < engine_key(&available, build)
    });
    if !newer {
        return Ok(None);
    }
    match policy {
        UpdatePolicy::Auto => {
            if updates.installed.is_none() {
                let first = install_release(service, Wanted::Latest { used: None }).await?;
                if engine_key(&first.version, first.build) >= engine_key(&available, build) {
                    return Ok(Some(first.version));
                }
            }
            let info = install_release(service, Wanted::Version(&available)).await?;
            Ok(Some(info.version))
        }
        _ => {
            if service.updates.first_notice(&available, build) {
                service
                    .events
                    .publish(&lb_api::events::engine::EngineUpdateAvailable {
                        version: available.clone(),
                        build,
                    });
            }
            Ok(Some(available))
        }
    }
}

/// The update loop of `lbd`: the first check a minute after the start, at once on a computer without an engine, then
/// every six hours. Each round also removes the engines a newer one has replaced for every profile meanwhile.
pub async fn run(service: Arc<Service>) {
    if !arrival::wants_first(&service) {
        tokio::time::sleep(FIRST_CHECK).await;
    }
    loop {
        let pause = round(&service).await;
        tidy(&service).await;
        tokio::time::sleep(pause).await;
    }
}

/// One round of the loop, and how long until the next one.
async fn round(service: &Arc<Service>) -> Duration {
    if arrival::wants_first(service)
        && let Err(problem) = arrival::first_engine(service.clone()).await
    {
        tracing::warn!(problem = problem.message, "the first engine did not come");
        // Somebody who ended the download asks for the next one.
        let ended = problem.data.detail.as_deref() == Some(CANCELLED);
        return if ended { CHECK_INTERVAL } else { FIRST_AGAIN };
    }
    if let Err(problem) = apply_policy(service).await
        && problem.problem != UpdateProblem::NoChannel
    {
        tracing::warn!(%problem, "engine update check");
    }
    CHECK_INTERVAL
}
