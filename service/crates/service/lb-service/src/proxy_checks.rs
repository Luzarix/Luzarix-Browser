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
    check.exit_lasts_s = exit_life(previous.as_ref(), &check, by_itself);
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

/// The shortest life of an exit address seen so far; a change counts when the proxy made it `by_itself`.
fn exit_life(before: Option<&ProxyCheck>, now: &ProxyCheck, by_itself: bool) -> Option<u32> {
    let before = before?;
    let known = before.exit_lasts_s;
    let (Some(then), Some(here)) = (&before.exit, &now.exit) else {
        return known;
    };
    if !by_itself || then.ips.iter().any(|ip| here.ips.contains(ip)) {
        return known;
    }
    let passed = (now.checked_at.0 - before.checked_at.0).whole_seconds();
    let passed = u32::try_from(passed).ok();
    known.into_iter().chain(passed).min()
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

    fn seen(ip: &str, at: i64, lasts: Option<u32>) -> ProxyCheck {
        let mut check: ProxyCheck = serde_json::from_value(serde_json::json!({
            "ok": true, "checked_at": "2026-12-25T12:00:00Z",
            "exit": { "ips": [ip], "country": "DE", "udp": true },
        }))
        .expect("a check");
        check.checked_at.0 += time::Duration::seconds(at);
        check.exit_lasts_s = lasts;
        check
    }

    #[test]
    fn an_exit_that_moves_by_itself_is_remembered_with_its_shortest_life() {
        let first = seen("192.0.2.1", 0, None);
        assert_eq!(exit_life(None, &first, true), None);
        let same = seen("192.0.2.1", 300, None);
        assert_eq!(exit_life(Some(&first), &same, true), None);
        let moved = seen("192.0.2.9", 300, None);
        assert_eq!(exit_life(Some(&first), &moved, true), Some(300));
        assert_eq!(
            exit_life(Some(&first), &moved, false),
            None,
            "the owner asked for it"
        );
        let before = seen("192.0.2.9", 300, Some(300));
        let later = seen("192.0.2.77", 4000, None);
        assert_eq!(exit_life(Some(&before), &later, true), Some(300));
        let mut dead = seen("192.0.2.9", 600, None);
        dead.exit = None;
        assert_eq!(exit_life(Some(&before), &dead, true), Some(300));
    }
}
