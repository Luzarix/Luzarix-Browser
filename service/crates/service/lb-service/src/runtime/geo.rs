//! The geo values of a profile, resolved from its route's exit before its first run and pinned in `state.json`
//! (plan §4.6 row 11): the exit IP by several services asked through the route, its place in the GeoIP database,
//! the languages, keyboard, time zone and a position from it, and whether the route carries UDP; the device's font and
//! voice sets are then those of the same language. Pinned values are never recomputed by themselves. A failure leaves them unresolved (the run uses fallbacks, the next start tries again)
//! and is reported as `profile.warning` `network.geo_unresolved`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use lb_api::events::profile::{ProfileWarning, WarningSource};
use lb_api::methods::service::settings::ServiceSettings;
use lb_gateway::Way;
use lb_geo::{DEFAULT_SERVICES, ExitIps, GeoIpDb, exit_ips, locate};
use lb_profile_schema::validation::MessageKey;
use lb_profile_schema::{ProfileId, Timestamp};
use lb_socks::{Address, Destination};
use lb_udp_relay::{UdpSupport, has_udp, probe::stun_binding_request};

use super::language_sets;
use crate::service::Service;

/// Set in tests of the service: no lookups on the internet.
pub const OFFLINE: &str = "LB_GEO_OFFLINE";

/// Resolves and pins the profile's geo values unless they are pinned already; reports a failure.
pub(crate) async fn pin(service: &Service, id: &ProfileId, way: &Way) {
    if std::env::var_os(OFFLINE).is_some() {
        return;
    }
    if let Err(problem) = resolve(service, id, way).await {
        tracing::warn!(profile = %id.0, "geo values not resolved: {problem}");
        service.events.publish(&ProfileWarning {
            id: *id,
            source: WarningSource::Network,
            message_key: MessageKey("network.geo_unresolved".into()),
            args: BTreeMap::from([("reason".to_string(), problem)]),
        });
    }
}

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

async fn resolve(service: &Service, id: &ProfileId, way: &Way) -> Result<(), String> {
    let (profile, mut state) = service.profiles.get(id).map_err(|e| e.to_string())?;
    if state.resolved.exit.is_some() {
        return Ok(());
    }
    let Way::Upstream(upstream) = way else {
        return Err("the route is blocked".into());
    };
    let exit = exit_now(service, way).await?;
    let database = database(service, &service.settings()).await?;
    let stun = Destination {
        address: Address::Domain("stun.cloudflare.com".into()),
        port: 3478,
    };
    // Without a proxy UDP goes out directly; through one, only an answer proves it.
    let udp = profile.network.proxy.is_none()
        || has_udp(
            upstream.as_ref(),
            &stun,
            &stun_binding_request(),
            Duration::from_secs(3),
        )
        .await
            == UdpSupport::Works;
    let located = locate(&exit, &database, udp, &profile.noise.seed).map_err(|e| e.to_string())?;
    language_sets::follow(service, &profile, &located.exit.country)?;
    state.resolved.at = Some(Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    ));
    state.resolved.exit = Some(located.exit);
    state.resolved.webrtc = Some(auto_webrtc(udp));
    state.resolved.quic = Some(udp);
    state.resolved.languages = Some(located.languages);
    state.resolved.keyboard = Some(located.keyboard);
    state.resolved.timezone = Some(located.timezone);
    state.resolved.geolocation = located.geolocation;
    service
        .profiles
        .write_state(&mut state)
        .map_err(|e| e.to_string())
}

/// What `webrtc: auto` means on a route (docs/network.md): real UDP where the route carries it (always without a
/// proxy), else TCP only.
pub(crate) fn auto_webrtc(udp: bool) -> lb_profile_schema::resolved::WebRtcEffective {
    if udp {
        lb_profile_schema::resolved::WebRtcEffective::ProxyUdp
    } else {
        lb_profile_schema::resolved::WebRtcEffective::TcpOnly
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
