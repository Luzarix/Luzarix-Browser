//! Checks of proxies for the service: the same ways out and resolvers as profile routes, the IP services and GeoIP
//! database of the settings; a listed proxy keeps its last check, and a change between working and failing is
//! announced as `proxy.health`.

use std::sync::Arc;

use lb_api::events::proxy::ProxyHealth;
use lb_api::methods::proxies::info::ProxyCheck;
use lb_geo::DEFAULT_SERVICES;
use lb_profile_schema::network::ProxyId;
use lb_proxy_check::Setup;
use lb_upstream::proxy_url::ProxyAddress;

use crate::errors::{ApiResult, from_store};
use crate::runtime::{geo, network};
use crate::service::Service;

/// The setup of checks: the settings' IP services (or the defaults) and the GeoIP database when it is available.
pub async fn setup(service: &Service) -> Setup {
    let settings = service.settings();
    let services = if settings.ip_check_services.is_empty() {
        DEFAULT_SERVICES.iter().map(|s| s.to_string()).collect()
    } else {
        settings.ip_check_services.clone()
    };
    let database = geo::database(service, &settings).await.ok();
    Setup::new(services, database)
}

/// Checks the proxy at `address`.
pub async fn check_address(service: &Service, address: &ProxyAddress) -> ApiResult<ProxyCheck> {
    let settings = network::settings(service)?;
    let upstream = lb_upstream::for_proxy(address, &settings)
        .map_err(|e| crate::errors::error(lb_api::ErrorKind::InvalidParams, e.to_string()))?;
    let setup = setup(service).await;
    Ok(lb_proxy_check::check(upstream, address.protocol, &setup).await)
}

/// Checks a listed proxy, keeps the result and announces a change of health.
pub async fn check_listed(service: &Arc<Service>, proxy: &ProxyId) -> ApiResult<ProxyCheck> {
    let address = network::address_of(service, proxy)?;
    let previous = service
        .proxies
        .all()
        .map_err(from_store)?
        .into_iter()
        .find(|r| r.id == proxy.0)
        .and_then(|r| r.last_check);
    let check = check_address(service, &address).await?;
    service
        .proxies
        .set_check(proxy.0, check.clone())
        .map_err(from_store)?;
    if previous.is_none_or(|p| p.ok != check.ok) {
        service.events.publish(&ProxyHealth {
            proxy: *proxy,
            ok: check.ok,
            latency_ms: check.latency_ms,
            error: check.error.clone(),
        });
    }
    Ok(check)
}
