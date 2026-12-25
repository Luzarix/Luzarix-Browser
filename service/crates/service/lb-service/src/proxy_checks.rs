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

/// Checks the proxy at `address`; `asked` names the service that tells the exit IP instead of the settings' ones.
pub async fn check_address(
    service: &Service,
    address: &ProxyAddress,
    asked: Option<&str>,
) -> ApiResult<ProxyCheck> {
    let settings = network::settings(service)?;
    let upstream = lb_upstream::for_proxy(address, &settings)
        .map_err(|e| crate::errors::error(lb_api::ErrorKind::InvalidParams, e.to_string()))?;
    let settings = service.settings();
    let setup = match asked {
        Some(url) => {
            Setup::asking(url).ok_or_else(|| invalid("service", "not an http or https URL"))?
        }
        None => Setup::new(geo::ip_services(&settings)),
    };
    let database = async { geo::database(service, &settings).await.ok() };
    Ok(lb_proxy_check::check(upstream, address.protocol, &setup, database).await)
}

/// Checks a listed proxy (`asked`: see [`check_address`]), keeps the result and announces a change of health.
pub async fn check_listed(
    service: &Arc<Service>,
    proxy: &ProxyId,
    asked: Option<&str>,
) -> ApiResult<ProxyCheck> {
    let address = network::address_of(service, proxy)?;
    let previous = service
        .proxies
        .all()
        .map_err(from_store)?
        .into_iter()
        .find(|r| r.id == proxy.0)
        .and_then(|r| r.last_check);
    let check = check_address(service, &address, asked).await?;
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
