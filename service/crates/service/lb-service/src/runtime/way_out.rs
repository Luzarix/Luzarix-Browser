//! The way out of a profile: directly, through its proxy, or through Tor. It is decided here and nowhere else.

use std::sync::{Arc, PoisonError};
use std::time::Duration;

use lb_api::ErrorKind;
use lb_api::methods::service::settings::DohServer;
use lb_gateway::Way;
use lb_profile_schema::network::{ProxyId, Route, TorRoute};
use lb_profile_schema::resolved::Resolved;
use lb_profile_schema::{Profile, ProfileState};
use lb_tor::{Place, TorWay};
use lb_upstream::doh::DohNames;
use lb_upstream::proxy_url::{ProxyAddress, protocol};
use lb_upstream::{Resolve, Settings, SystemNames, Upstream};

use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;

/// Connections that wait logged in at a profile's proxy while it is used: a page that connects to a few hosts at once
/// finds them, a quiet profile keeps none.
const READY: usize = 4;

/// The resolver of target names and the DNS-over-HTTPS server it asks.
pub(crate) type TargetNames = (DohServer, Arc<dyn Resolve>);

/// How routes reach the internet: proxy servers' names by the system resolver (as any proxy client does), target
/// names only over DNS over HTTPS (direct mode, SOCKS4) — never by the system resolver.
pub(crate) fn settings(service: &Service) -> ApiResult<Settings> {
    let server = service.settings().dns_over_https;
    let mut cached = service
        .target_names
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let targets = match cached.as_ref() {
        Some((made_for, names)) if *made_for == server => names.clone(),
        _ => {
            let names: Arc<dyn Resolve> = Arc::new(
                DohNames::new(&server, &[], Duration::from_secs(10))
                    .map_err(|e| error(ErrorKind::InvalidParams, e.to_string()))?,
            );
            *cached = Some((server, names.clone()));
            names
        }
    };
    Ok(Settings {
        servers: Arc::new(SystemNames),
        targets,
        ..Settings::default()
    })
}

/// A way out, and what is known of it when it goes through Tor.
#[derive(Debug, Clone)]
pub(crate) struct WayOut {
    /// The way as the gateway takes it.
    pub(crate) way: Way,
    /// The same way when it goes through Tor: its exit can be changed.
    pub(crate) tor: Option<Arc<TorWay>>,
}

impl From<Way> for WayOut {
    fn from(way: Way) -> WayOut {
        WayOut { way, tor: None }
    }
}

impl WayOut {
    /// The way with UDP and with IPv6 only where asked for.
    pub(crate) fn carrying(self, udp: bool, ipv6: bool) -> WayOut {
        let way = match self.way {
            Way::Upstream(upstream) => Way::Upstream(lb_upstream::carrying(upstream, udp, ipv6)),
            blocked @ Way::Blocked(_) => blocked,
        };
        WayOut { way, ..self }
    }
}

/// The way out of a run of `profile`. A proxy that is not in the list (or cannot be used) is an error: the profile does
/// not start rather than go out another way.
pub(crate) fn of(service: &Service, profile: &Profile, state: &ProfileState) -> ApiResult<WayOut> {
    let settings = || {
        settings(service).map(|settings| Settings {
            ready: READY,
            ..settings
        })
    };
    let upstream: Arc<dyn Upstream> = match &profile.network.route {
        Route::Direct => lb_upstream::direct(&settings()?),
        Route::Proxy(proxy) => {
            let address = address_of(service, proxy)?;
            let unusable = |e| format!("the profile's proxy: {e}");
            lb_upstream::for_proxy(&address, &settings()?)
                .map_err(|e| error(ErrorKind::InvalidParams, unusable(e)))?
        }
        Route::Tor(tor) => {
            let way = Arc::new(service.tor.way(place(
                tor,
                &profile.network.route,
                &state.resolved,
            )));
            return Ok(WayOut {
                way: Way::Upstream(way.clone()),
                tor: Some(way),
            });
        }
    };
    Ok(Way::Upstream(upstream).into())
}

/// Where the exit of a profile has to be: in the country it was told, else where its clock and languages belong.
fn place(tor: &TorRoute, route: &Route, resolved: &Resolved) -> Place {
    match (&tor.country, resolved.exit_through(route)) {
        (Some(country), _) => Place::Only(country.clone()),
        (None, Some(exit)) => Place::Rather(exit.country.clone()),
        (None, None) => Place::Anywhere,
    }
}

pub(crate) fn address_of(service: &Service, proxy: &ProxyId) -> ApiResult<ProxyAddress> {
    let record = service
        .proxies
        .all()
        .map_err(from_store)?
        .into_iter()
        .find(|r| r.id == proxy.0)
        .ok_or_else(|| {
            error(
                ErrorKind::NotFound,
                "the profile's proxy is not in the proxy list",
            )
        })?;
    let protocol = protocol(&record.protocol).ok_or_else(|| {
        error(
            ErrorKind::InvalidParams,
            format!("unknown proxy protocol {}", record.protocol),
        )
    })?;
    let password = service
        .secrets
        .proxy_password(&record.id.to_string())
        .map_err(from_store)?
        .map(|secret| secret.expose().clone());
    Ok(ProxyAddress {
        protocol,
        host: record.host,
        port: record.port,
        username: record.username,
        password,
    })
}
