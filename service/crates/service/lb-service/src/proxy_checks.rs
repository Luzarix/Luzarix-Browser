//! Checks of proxies for the service: the same ways out and resolvers as profile routes, the IP services and GeoIP
//! database of the settings; a listed proxy keeps its last check, a change between working and failing is announced as
//! `proxy.health`, and an exit that moved to another country to the running profiles behind it.

use std::sync::Arc;

use lb_api::events::proxy::ProxyHealth;
use lb_api::methods::profiles::info::RunStatus;
use lb_api::methods::proxies::info::ProxyCheck;
use lb_profile_schema::network::ProxyId;
use lb_proxy_check::Setup;
use lb_upstream::proxy_url::ProxyAddress;

use crate::errors::{ApiResult, from_store, invalid};
use crate::runtime::{exit_values, geo, network};
use crate::service::Service;

/// Checks the proxy at `address`; `asked` names the service that tells the exit IP instead of the settings' ones, `before`
/// is what the last check of this proxy found.
pub async fn check_address(
    service: &Service,
    address: &ProxyAddress,
    asked: Option<&str>,
    before: Option<&ProxyCheck>,
) -> ApiResult<ProxyCheck> {
    let settings = network::settings(service)?;
    let upstream = lb_upstream::for_proxy(address, &settings)
        .map_err(|e| crate::errors::error(lb_api::ErrorKind::InvalidParams, e.to_string()))?;
    let settings = service.settings();
    let mut setup = match asked {
        Some(url) => {
            Setup::asking(url).ok_or_else(|| invalid("service", "not an http or https URL"))?
        }
        None => Setup::new(geo::ip_services(&settings)),
    };
    setup.known = before.and_then(|check| Some((check.exit.as_ref()?.ips.clone(), check.system?)));
    let database = async { geo::database(service, &settings).await.ok() };
    Ok(lb_proxy_check::check(upstream, address.protocol, &setup, database).await)
}

/// Checks a listed proxy (`asked`: see [`check_address`]), keeps the result and announces a change of health.
pub async fn check_listed(
    service: &Arc<Service>,
    proxy: &ProxyId,
    asked: Option<&str>,
) -> ApiResult<ProxyCheck> {
    check_kept(service, proxy, asked, true).await
}

/// Checks a listed proxy whose owner has just asked for another exit address.
pub async fn check_rotated(service: &Arc<Service>, proxy: &ProxyId) -> ApiResult<ProxyCheck> {
    check_kept(service, proxy, None, false).await
}

async fn check_kept(
    service: &Arc<Service>,
    proxy: &ProxyId,
    asked: Option<&str>,
    by_itself: bool,
) -> ApiResult<ProxyCheck> {
    let address = network::address_of(service, proxy)?;
    let previous = service
        .proxies
        .all()
        .map_err(from_store)?
        .into_iter()
        .find(|r| r.id == proxy.0)
        .and_then(|r| r.last_check);
    let mut check = check_address(service, &address, asked, previous.as_ref()).await?;
    follow_exit(previous.as_ref(), &mut check, by_itself);
    service
        .proxies
        .set_check(proxy.0, check.clone())
        .map_err(from_store)?;
    tell_moved(service, proxy, previous.as_ref(), &check);
    if previous.is_none_or(|p| p.ok != check.ok) {
        service.events.publish(&ProxyHealth {
            proxy: *proxy,
            ok: check.ok,
            latency_ms: check.latency_ms,
            reason: check.reason,
            error: check.error.clone(),
        });
    }
    Ok(check)
}

/// Carries what the checks know of the exit's addresses on to `now`: since when it has the present one, and the shortest
/// life of one that came and went. One change alone says nothing of a life: a home connection gets another address once
/// a day, and two checks can fall around that moment. A change ends a life when the proxy made it `by_itself`.
fn follow_exit(before: Option<&ProxyCheck>, now: &mut ProxyCheck, by_itself: bool) {
    let Some(before) = before else { return };
    now.exit_lasts_s = before.exit_lasts_s;
    let (Some(then), Some(here)) = (&before.exit, &now.exit) else {
        return;
    };
    if then.ips.iter().any(|ip| here.ips.contains(ip)) {
        now.exit_after = before.exit_after;
        return;
    }
    now.exit_after = Some(before.checked_at);
    let life = before
        .exit_after
        .filter(|_| by_itself)
        .and_then(|after| u32::try_from((now.checked_at.0 - after.0).whole_seconds()).ok());
    now.exit_lasts_s = before.exit_lasts_s.into_iter().chain(life).min();
}

/// Warns the running profiles whose clock and languages belong to another country than the one `proxy` leaves in now;
/// once per move: when the check before saw another country too.
fn tell_moved(service: &Service, proxy: &ProxyId, before: Option<&ProxyCheck>, now: &ProxyCheck) {
    let country = |check: &ProxyCheck| check.exit.as_ref().map(|exit| exit.country.clone());
    let Some(here) = country(now) else { return };
    if before.and_then(country).as_ref() == Some(&here) {
        return;
    }
    for id in service.profiles_with_status(RunStatus::Running) {
        let Ok((profile, state)) = service.profiles.get(&id) else {
            continue;
        };
        let pinned = state.resolved.exit.map(|exit| exit.country);
        if let Some(pinned) = pinned.filter(|pinned| *pinned != here)
            && profile.network.proxy.as_ref() == Some(proxy)
        {
            exit_values::exit_moved(service, &id, &pinned, &here);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The checks of one proxy in turn: the second, the address found (none: it failed) and whether it was left alone.
    fn followed(checks: &[(i64, &str, bool)]) -> Option<u32> {
        let mut last: Option<ProxyCheck> = None;
        for (at, ip, by_itself) in checks {
            let mut check: ProxyCheck = serde_json::from_value(serde_json::json!({
                "ok": true, "checked_at": "2026-12-25T12:00:00Z",
                "exit": { "ips": [if ip.is_empty() { ONE } else { ip }], "country": "DE", "udp": true },
            }))
            .expect("a check");
            check.checked_at.0 += time::Duration::seconds(*at);
            check.exit = check.exit.filter(|_| !ip.is_empty());
            follow_exit(last.as_ref(), &mut check, *by_itself);
            last = Some(check);
        }
        last.and_then(|check| check.exit_lasts_s)
    }

    const ONE: &str = "192.0.2.1";
    const TWO: &str = "192.0.2.2";
    const THREE: &str = "192.0.2.3";

    #[test]
    fn one_change_says_nothing_of_how_long_an_address_lasts() {
        assert_eq!(followed(&[(0, ONE, true)]), None);
        assert_eq!(followed(&[(0, ONE, true), (300, ONE, true)]), None);
        assert_eq!(followed(&[(0, ONE, true), (22, TWO, true)]), None);
    }

    #[test]
    fn an_address_that_came_and_went_lasted_at_most_the_time_between_its_neighbours() {
        let moves = [
            (0, ONE, true),
            (60, TWO, true),
            (200, TWO, true),
            (320, THREE, true),
        ];
        assert_eq!(followed(&moves), Some(320));
        let later = [&moves[..], &[(9000, ONE, true), (9900, ONE, true)]].concat();
        assert_eq!(followed(&later), Some(320), "the shortest one stays");
    }

    #[test]
    fn a_change_the_owner_asked_for_and_a_failed_check_end_no_life() {
        assert_eq!(
            followed(&[(0, ONE, true), (60, TWO, true), (90, THREE, false)]),
            None
        );
        assert_eq!(
            followed(&[
                (0, ONE, true),
                (60, TWO, true),
                (90, "", true),
                (120, THREE, true)
            ]),
            None
        );
    }
}
