//! The exit of a profile that goes through Tor. Tor's own idea of where a relay stands differs now and then from the
//! GeoIP database, which is what sites go by; and some exits answer nobody. So the exit is looked at before the run,
//! and another one is taken when it does not fit. While the profile runs, every circuit after the first brings another
//! address: it is written down, and the user is told when it belongs to another country.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::events::profile::ProfileUpdated;
use lb_geo::Located;
use lb_profile_schema::locale::CountryCode;
use lb_profile_schema::resolved::Exit;
use lb_profile_schema::{Profile, ProfileId, ProfileState};
use lb_tor::{Place, TorWay};
use tokio::sync::watch;

use super::exit_measure::{Unknown, measure};
use super::geo::OFFLINE;
use super::{WayOut, exit_values};
use crate::convert::summary_of;
use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;

/// How many exits are looked at for one that fits.
const TRIES: u32 = 4;

/// The country the exit has to be in: the one asked for, else the one the values belong to.
fn wanted(profile: &Profile, state: &ProfileState) -> Option<CountryCode> {
    let route = &profile.network.route;
    let asked = route.tor().and_then(|tor| tor.country.clone());
    asked.or_else(|| Some(state.resolved.exit_through(route)?.country.clone()))
}

/// The exit of now when it answers and leaves where the profile's clock and languages belong, else the next one that
/// does; the last one when none does.
pub(super) async fn fitting(
    service: &Service,
    profile: &Profile,
    state: &ProfileState,
    out: &WayOut,
    tor: &TorWay,
) -> Result<Located, Unknown> {
    let wanted = wanted(profile, state);
    // Asked for by itself: why there is no circuit says more than that no service answered.
    tor.opened().await.map_err(Unknown::Closed)?;
    let mut tries = 1;
    loop {
        let found = measure(service, profile, &out.way).await;
        let fits = match &found {
            Ok(found) => wanted.as_ref().is_none_or(|c| *c == found.exit.country),
            Err(Unknown::Silent(_)) => false,
            Err(Unknown::Closed(_) | Unknown::Stopped | Unknown::Place(_)) => true,
        };
        if fits || tries == TRIES {
            return found;
        }
        tries += 1;
        if let Err(problem) = tor.change_exit().await {
            tracing::info!(profile = %profile.id.0, %problem, "no other exit to look at");
            return found;
        }
    }
}

/// Gives a running profile another exit (`profiles.change_exit`).
pub(crate) async fn change(service: &Service, id: &ProfileId) -> ApiResult<Exit> {
    let out = service.runtime.way_out(id);
    let out = out.ok_or_else(|| error(ErrorKind::InvalidState, "the profile is not running"))?;
    let elsewhere = || {
        error(
            ErrorKind::NotSupported,
            "the profile does not go through Tor",
        )
    };
    let tor = out.tor.as_ref().ok_or_else(elsewhere)?;
    let (profile, state) = service.profiles.get(id).map_err(from_store)?;
    let failed = |problem: String| error(ErrorKind::ProxyFailed, problem);
    tor.change_exit().await.map_err(failed)?;
    let found = fitting(service, &profile, &state, &out, tor).await;
    let found = found.map_err(|unknown| failed(unknown.to_string()))?;
    follow(service, id, &found);
    Ok(found.exit)
}

/// Writes the exit of a running profile down and tells the clients.
fn follow(service: &Service, id: &ProfileId, found: &Located) {
    let Ok((profile, state)) = service.profiles.get(id) else {
        return;
    };
    let pinned = state.resolved.exit.as_ref().map(|exit| &exit.country);
    if let Some(pinned) = pinned.filter(|pinned| **pinned != found.exit.country) {
        exit_values::exit_moved(service, id, pinned, &found.exit.country);
    }
    exit_values::keep_exit(service, id, &found.exit);
    service.events.publish(&ProfileUpdated {
        profile: summary_of(service, &profile),
        by: None,
    });
}

/// Follows the exit of a running profile until its run ends; `openings` counts the circuits since the start has looked
/// at the exit.
pub(super) fn watch(
    service: &Arc<Service>,
    id: &ProfileId,
    openings: Option<watch::Receiver<u64>>,
) {
    let Some(mut openings) = openings else { return };
    if std::env::var_os(OFFLINE).is_some() {
        return;
    }
    let (service, id) = (service.clone(), *id);
    // The way itself is not held: it ends with the run, and `openings` with it.
    tokio::spawn(async move {
        while openings.changed().await.is_ok() {
            let Some(out) = service.runtime.way_out(&id) else {
                return;
            };
            let Ok((profile, _)) = service.profiles.get(&id) else {
                return;
            };
            match measure(&service, &profile, &out.way).await {
                Ok(found) => follow(&service, &id, &found),
                Err(problem) => {
                    tracing::warn!(profile = %id.0, "the next exit is not known: {problem}");
                }
            }
        }
    });
}

/// From now on another circuit leaves in the country the values belong to; one that was chosen holds anyway.
pub(super) fn stay(tor: &TorWay, profile: &Profile, state: &ProfileState) {
    let route = &profile.network.route;
    let chosen = route.tor().is_some_and(|tor| tor.country.is_some());
    if let Some(exit) = state.resolved.exit_through(route).filter(|_| !chosen) {
        tor.keep_to(Place::Rather(exit.country.clone()));
    }
}
