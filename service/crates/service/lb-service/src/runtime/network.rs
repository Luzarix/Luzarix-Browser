//! The network of a running profile: its way out (its proxy, or direct without one) and, for its host, a gateway
//! listener and a route token. The route ends when the run ends; nothing of the profile leaves another way.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use lb_api::ErrorKind;
use lb_api::methods::service::settings::DohServer;
use lb_control::route::NetworkRoute;
use lb_gateway::{DnsEndpoint, Gateway, Listener, Token, Way};
use lb_profile_schema::network::ProxyId;
use lb_profile_schema::{Profile, ProfileId};
use lb_upstream::doh::DohNames;
use lb_upstream::proxy_url::{ProxyAddress, protocol};
use lb_upstream::{Resolve, Settings, SystemNames};

use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;

/// A host's gateway listener and the profile's route; dropping it ends the route and its sessions.
#[derive(Debug)]
pub(crate) struct HostNetwork {
    gateway: Gateway,
    listener: Listener,
    token: Token,
    dns: DnsEndpoint,
    lan_address: Ipv4Addr,
}

impl HostNetwork {
    /// What the engine is told.
    pub(crate) fn route(&self) -> NetworkRoute {
        NetworkRoute {
            gateway: self.listener.address(),
            token: self.token.as_str().to_string(),
        }
    }

    /// The route's token.
    pub(crate) fn token(&self) -> Token {
        self.token.clone()
    }

    /// Every address the host's engine may connect to: the gateway and the route's DNS endpoint.
    pub(crate) fn addresses(&self) -> Vec<SocketAddr> {
        vec![self.listener.address(), self.dns.address()]
    }

    /// The device's address in its home network.
    pub(crate) fn lan_address(&self) -> IpAddr {
        self.lan_address.into()
    }

    /// The route as the host gets it at start, in its environment like the control channel's token (ADR 0008): the
    /// gateway, the route's user name, the transparent mode and the route's DNS endpoint (ADR 0006), and the
    /// device's address in its home network (WebRTC's host candidate).
    pub(crate) fn environment(&self) -> Vec<(String, String)> {
        vec![
            (
                "LUZARIX_GATEWAY".into(),
                self.listener.address().to_string(),
            ),
            (
                "LUZARIX_GATEWAY_TOKEN".into(),
                self.token.as_str().to_string(),
            ),
            ("LUZARIX_GATEWAY_MODE".into(), "transparent".into()),
            ("LUZARIX_GATEWAY_DNS".into(), self.dns.address().to_string()),
            ("LUZARIX_LAN_ADDRESS".into(), self.lan_address.to_string()),
        ]
    }
}

impl Drop for HostNetwork {
    fn drop(&mut self) {
        self.gateway.routes().remove(&self.token);
    }
}

/// Opens a listener and a route for a run of the profile `id`; without UDP when its exit is known to carry none,
/// and behind a proxy with IPv6 only when connections leave over it.
pub(crate) async fn open(
    service: &Service,
    id: &ProfileId,
    way: Way,
) -> Result<HostNetwork, String> {
    let (profile, state) = service.profiles.get(id).map_err(|e| e.to_string())?;
    let exit = state.resolved.exit;
    let udp = exit.as_ref().is_none_or(|exit| exit.udp);
    // Without a proxy the way out itself looks whether this computer has IPv6.
    let ipv6 = profile.network.proxy.is_none()
        || exit.is_some_and(|exit| exit.ips.iter().any(IpAddr::is_ipv6));
    let way = match way {
        Way::Upstream(upstream) => Way::Upstream(lb_upstream::carrying(upstream, udp, ipv6)),
        way => way,
    };
    let lan_address = lb_generator::lan_address(&profile.noise.seed);
    open_way(service, id.0.to_string(), way, Some(lan_address)).await
}

/// Opens a listener and a route `name` that goes `way`, for a device with `lan_address` in its home network.
pub(crate) async fn open_way(
    service: &Service,
    name: String,
    way: Way,
    lan_address: Option<Ipv4Addr>,
) -> Result<HostNetwork, String> {
    let listener = service
        .gateway
        .listen()
        .await
        .map_err(|e| format!("the gateway did not open: {e}"))?;
    let token = service.gateway.routes().add(name, way);
    let dns = match service.gateway.dns_endpoint(&token).await {
        Ok(Some(dns)) => dns,
        Ok(None) | Err(_) => {
            service.gateway.routes().remove(&token);
            return Err("the gateway's DNS endpoint did not open".into());
        }
    };
    Ok(HostNetwork {
        gateway: service.gateway.clone(),
        listener,
        token,
        dns,
        lan_address: lan_address.unwrap_or(Ipv4Addr::LOCALHOST),
    })
}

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

/// The profile's way out: its proxy, or the direct connector without one. A proxy that is not in the list (or
/// cannot be used) is an error: the profile does not start rather than go out another way.
pub(crate) fn way(service: &Service, profile: &Profile) -> ApiResult<Way> {
    let settings = Settings {
        ready: READY,
        ..settings(service)?
    };
    let Some(proxy) = &profile.network.proxy else {
        return Ok(Way::Upstream(lb_upstream::direct(&settings)));
    };
    let address = address_of(service, proxy)?;
    let upstream = lb_upstream::for_proxy(&address, &settings).map_err(|e| {
        error(
            ErrorKind::InvalidParams,
            format!("the profile's proxy: {e}"),
        )
    })?;
    Ok(Way::Upstream(upstream))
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
