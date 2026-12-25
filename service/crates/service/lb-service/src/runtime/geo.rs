//! What the service asks about a route's exit: its addresses by several services through the route itself, and the
//! GeoIP database that knows their place. [`super::exit_values`] pins the answers for a profile.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use lb_api::methods::service::settings::ServiceSettings;
use lb_gateway::Way;
use lb_geo::{DEFAULT_SERVICES, ExitIps, GeoIpDb, exit_ips};

use crate::service::Service;

/// Set in tests of the service: no lookups on the internet.
pub const OFFLINE: &str = "LB_GEO_OFFLINE";

/// The addresses the route `way` leaves with now, as the IP services see them.
pub(crate) async fn exit_now(service: &Service, way: &Way) -> Result<ExitIps, String> {
    if std::env::var_os(OFFLINE).is_some() {
        return Err("no lookups in tests".into());
    }
    let Way::Upstream(upstream) = way else {
        return Err("the route is blocked".into());
    };
    let services = ip_services(&service.settings());
    exit_ips(upstream.clone(), &services, &[], Duration::from_secs(8))
        .await
        .map_err(|e| e.to_string())
}

/// The "what is my IP" services: the user's own, else the built-in ones.
pub(crate) fn ip_services(settings: &ServiceSettings) -> Vec<String> {
    if settings.ip_check_services.is_empty() {
        DEFAULT_SERVICES.iter().map(|s| s.to_string()).collect()
    } else {
        settings.ip_check_services.clone()
    }
}

/// The user's own database when set, else the built-in DB-IP edition of this month (downloaded when missing).
pub(crate) async fn database(
    service: &Service,
    settings: &ServiceSettings,
) -> Result<Arc<GeoIpDb>, String> {
    let path = match &settings.geoip_database {
        Some(own) => PathBuf::from(&own.0),
        None if std::env::var_os(OFFLINE).is_some() => return Err("no lookups in tests".into()),
        None => {
            let _turn = service.geoip.fetching().await;
            let folder = service.layout.root().join("catalog").join("geoip");
            let today = time::OffsetDateTime::now_utc().date();
            lb_geo::update::ensure(&folder, lb_geo::update::DBIP_SOURCE, today)
                .await
                .map_err(|e| e.to_string())?
        }
    };
    service.geoip.read(path).await
}
