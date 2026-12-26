//! Extensions of profiles (ADR 0013): a closed profile keeps changes in its data folder until its next start
//! ([`closed`]), an open one gets them through its engine ([`open`]). `start.extensions` of the profile lists the ones
//! that are on, whoever switched them.

pub(crate) mod closed;
pub(crate) mod open;

use std::collections::BTreeMap;
use std::io::ErrorKind as IoKind;
use std::path::PathBuf;

use lb_api::events::extension::ExtensionsChanged;
use lb_api::events::profile::{ProfileWarning, WarningSource};
use lb_api::methods::profiles::info::RunStatus;
use lb_api::{ErrorKind, ErrorObject};
use lb_control::host::HostWarning;
use lb_engine_link::{EngineEvent, EngineLink};
use lb_extensions::{ExtensionError, ExtensionProblem, Library};
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;
use lb_profile_schema::validation::MessageKey;
use serde_json::Value;

use crate::errors::{ApiResult, error, from_store};
use crate::holds::Refusal;
use crate::service::Service;

/// Most extensions that are on in one profile (`start.extensions`).
const MAX_ENABLED: usize = 64;

/// Where a change to a profile's extensions goes.
pub(crate) enum Place {
    /// Into its data folder.
    Closed(PathBuf),
    /// To its engine.
    Open(EngineLink),
}

/// The library of the service.
pub(crate) fn library(service: &Service) -> Library {
    Library::in_folder(service.layout.extensions())
}

/// Where the extensions of a profile are changed now; `busy` while it starts or stops.
pub(crate) fn place(service: &Service, id: &ProfileId) -> ApiResult<Place> {
    if service.registry.in_use(id) {
        return Err(Refusal::InUse.told(""));
    }
    match service.registry.status(id) {
        RunStatus::Running => service.runtime.link(id).map(Place::Open),
        RunStatus::Stopped | RunStatus::Crashed => Ok(Place::Closed(service.layout.user_data(id))),
        RunStatus::Starting | RunStatus::Stopping => Err(error(
            ErrorKind::Busy,
            "the profile is starting or stopping",
        )),
    }
}

/// A problem of a package as an API error; `detail` is its stable code.
pub(crate) fn from_extension(problem: ExtensionError) -> ErrorObject {
    let kind = match problem.problem {
        ExtensionProblem::Missing => ErrorKind::NotFound,
        ExtensionProblem::Io(IoKind::StorageFull) => ErrorKind::Resource,
        ExtensionProblem::Io(_) => ErrorKind::InternalError,
        _ => ErrorKind::InvalidParams,
    };
    error(kind, problem.message).with_detail(problem.problem.code())
}

/// Runs disk work of this crate off the async threads.
pub(crate) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ExtensionError> + Send + 'static,
) -> ApiResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| error(ErrorKind::InternalError, e.to_string()))?
        .map_err(from_extension)
}

/// The extensions of a profile that are on.
pub(crate) fn enabled(service: &Service, id: &ProfileId) -> ApiResult<Vec<ExtensionId>> {
    let (profile, _) = service.profiles.get(id).map_err(from_store)?;
    Ok(profile.start.extensions)
}

/// `resource` when one more extension that is on would be too many.
pub(crate) fn room_for(service: &Service, id: &ProfileId, one: &ExtensionId) -> ApiResult<()> {
    let on = enabled(service, id)?;
    if on.len() >= MAX_ENABLED && !on.contains(one) {
        return Err(error(
            ErrorKind::Resource,
            format!("a profile has at most {MAX_ENABLED} extensions that are on"),
        ));
    }
    Ok(())
}

/// Writes the extensions that are on into the profile when they differ from what it has.
pub(crate) fn store_enabled(
    service: &Service,
    id: &ProfileId,
    mut on: Vec<ExtensionId>,
) -> ApiResult<()> {
    on.sort();
    on.dedup();
    on.truncate(MAX_ENABLED);
    if enabled(service, id)? == on {
        return Ok(());
    }
    let change = |profile: &mut lb_profile_schema::Profile| profile.start.extensions = on;
    service
        .profiles
        .update(id, None, change)
        .map_err(from_store)?;
    Ok(())
}

/// Switches one extension in the profile's list.
pub(crate) fn switch(
    service: &Service,
    id: &ProfileId,
    extension: &ExtensionId,
    on: bool,
) -> ApiResult<()> {
    let mut list = enabled(service, id)?;
    list.retain(|other| other != extension);
    if on {
        list.push(extension.clone());
    }
    store_enabled(service, id, list)
}

/// Tells the clients that the extensions of a closed profile changed (the engine tells it for an open one).
pub(crate) fn announce(service: &Service, id: &ProfileId) {
    if let Ok(enabled) = enabled(service, id) {
        service.events.publish(&ExtensionsChanged {
            profile: *id,
            enabled,
        });
    }
}

/// Takes the part of an engine event that concerns extensions: what is on goes into the profile, a package that could
/// not be installed becomes a warning of the profile.
pub(crate) fn observe(service: &Service, event: &EngineEvent) {
    match event.method.as_str() {
        "extensions.changed" => {
            if let Ok(changed) = read::<ExtensionsChanged>(&event.params) {
                let _ = store_enabled(service, &changed.profile, changed.enabled);
            }
        }
        "host.warning" => {
            let warning = read::<HostWarning>(&event.params).ok();
            let Some(warning) = warning.filter(|w| w.category == "extensions") else {
                return;
            };
            if let Some(id) = warning.profile {
                service.events.publish(&ProfileWarning {
                    id,
                    source: WarningSource::Engine,
                    message_key: MessageKey("engine.extension_not_installed".into()),
                    args: BTreeMap::from([("reason".to_string(), warning.message)]),
                });
            }
        }
        _ => {}
    }
}

fn read<T: serde::de::DeserializeOwned>(params: &Value) -> serde_json::Result<T> {
    T::deserialize(params)
}
