//! The engine a start gets: the one it names, or on `latest` the release that has reached the profile
//! ([`lb_engine_store::rollout`]). Never an engine older than one the profile ran on.

use lb_api::methods::engines::choice::{EngineAlias, EngineChoice};
use lb_api::methods::engines::info::EngineChannel;
use lb_api::{ErrorKind, ErrorObject};
use lb_engine_store::EngineInstall;
use lb_engine_store::rollout::NoRelease;
use lb_engine_store::store::engines_managed;
use lb_engine_store::versions::older;
use lb_profile_schema::ProfileId;

use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;
use crate::updates::arrival::missing;

/// Detail of the error of a start that has only withdrawn engines to choose from.
const WITHDRAWN: &str = "engine_withdrawn";

/// The engine a profile may start on; none for a profile that was handed over.
pub(super) fn engine_for(
    service: &Service,
    id: &ProfileId,
    choice: &EngineChoice,
) -> ApiResult<EngineInstall> {
    let (_, state) = service.profiles.get(id).map_err(from_store)?;
    if state.transferred.is_some() {
        return Err(error(
            ErrorKind::InvalidState,
            "the profile was handed over; reclaim it first",
        ));
    }
    let engines = &service.runtime.engines;
    let used = state.highest_engine.as_ref();
    if *choice == EngineChoice::Alias(EngineAlias::Latest) && engines_managed() {
        let installs = engines.installs();
        let chosen = crate::updates::rollout(service).choose(&installs, id, used);
        return chosen.cloned().map_err(refusal);
    }
    let install = engines
        .resolve(choice)
        .map_err(|problem| error(ErrorKind::EngineUnavailable, problem.0))?;
    match used {
        Some(used)
            if install.channel == EngineChannel::Release && older(&install.version, used) =>
        {
            Err(refusal(NoRelease::Older {
                used: used.clone(),
                newest: install.version,
            }))
        }
        _ => Ok(install),
    }
}

/// The same; none when an engine is on its way or, without any, may be fetched: the start waits for it.
pub(super) fn engine_or_wait(
    service: &Service,
    id: &ProfileId,
    choice: &EngineChoice,
) -> ApiResult<Option<EngineInstall>> {
    match engine_for(service, id, choice) {
        Ok(install) => Ok(Some(install)),
        Err(problem) if may_come(service, choice, &problem) => Ok(None),
        Err(problem) => Err(problem),
    }
}

/// Whether an engine that is not here yet may be the one a start lacks.
fn may_come(service: &Service, choice: &EngineChoice, problem: &ErrorObject) -> bool {
    let latest = *choice == EngineChoice::Alias(EngineAlias::Latest);
    let lacks_engine = matches!(
        problem.data.kind,
        ErrorKind::EngineUnavailable | ErrorKind::Incompatible
    );
    lacks_engine
        && engines_managed()
        && *choice != EngineChoice::Alias(EngineAlias::Dev)
        && service.updates.channel().is_ok()
        && (service.updates.arrival.is_under_way() || latest && missing(service))
}

fn refusal(problem: NoRelease) -> ErrorObject {
    let message = problem.to_string();
    match problem {
        NoRelease::Older { .. } => error(ErrorKind::Incompatible, message),
        NoRelease::NoneInstalled => error(ErrorKind::EngineUnavailable, message),
        NoRelease::Withdrawn(_) => {
            error(ErrorKind::EngineUnavailable, message).with_detail(WITHDRAWN)
        }
    }
}
