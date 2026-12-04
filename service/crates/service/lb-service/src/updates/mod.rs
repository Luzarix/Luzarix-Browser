//! Engine versions of the service: the release channel, installs one at a time, and the update check that runs by
//! the `engine_updates` policy (`auto` installs, `notify` tells clients once per version, `off` never asks).

mod install;

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lb_api::methods::engines::check_updates::EngineUpdates;
use lb_api::methods::service::settings::UpdatePolicy;
use lb_engine_store::release_keys::{RELEASE_KEYS, channel_url};
use lb_engine_store::{ReleaseChannel, UpdateError, UpdateProblem};
use lb_profile_schema::{EngineVersion, Timestamp};

pub use install::{engine_info, install_dev, install_release};

use crate::service::Service;

/// How often the service asks the channel.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

/// Delay of the first check after the service starts.
pub const FIRST_CHECK: Duration = Duration::from_secs(60);

/// Update state of the service.
#[derive(Debug, Default)]
pub struct Updates {
    channel: Mutex<Option<ReleaseChannel>>,
    pub(crate) installing: tokio::sync::Mutex<()>,
    notified: Mutex<HashSet<EngineVersion>>,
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

    fn first_notice(&self, version: &EngineVersion) -> bool {
        self.notified
            .lock()
            .map(|mut seen| seen.insert(version.clone()))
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

/// Asks the channel for the newest release this service may install.
pub async fn check(service: &Service) -> Result<EngineUpdates, UpdateError> {
    let channel = service.updates.channel()?;
    let releases = channel.releases().await?;
    let installed = service.runtime.engines.newest_release().map(|i| i.version);
    let available =
        lb_engine_store::channel::choose(&releases, crate::service::SERVICE_VERSION, None)
            .map(|m| m.version.clone());
    Ok(EngineUpdates {
        installed,
        available,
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
    let newer = updates
        .installed
        .as_ref()
        .is_none_or(|installed| lb_engine_store::versions::older(installed, &available));
    if !newer {
        return Ok(None);
    }
    match policy {
        UpdatePolicy::Auto => install_release(service, Some(&available))
            .await
            .map(|info| Some(info.version)),
        _ => {
            if service.updates.first_notice(&available) {
                service
                    .events
                    .publish(&lb_api::events::engine::EngineUpdateAvailable {
                        version: available.clone(),
                    });
            }
            Ok(Some(available))
        }
    }
}

/// The update loop of `lbd`: the first check a minute after the start, then every six hours.
pub async fn run(service: Arc<Service>) {
    tokio::time::sleep(FIRST_CHECK).await;
    loop {
        if let Err(problem) = apply_policy(&service).await
            && problem.problem != UpdateProblem::NoChannel
        {
            tracing::warn!(%problem, "engine update check");
        }
        tokio::time::sleep(CHECK_INTERVAL).await;
    }
}
