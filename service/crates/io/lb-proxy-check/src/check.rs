//! One proxy: the latency of a connection through it, its exit addresses (several services, majority vote), the
//! place of the exit in the GeoIP database, UDP (answered, and leaving from the same address), the system of the device
//! it leaves by, remote DNS and IPv6. The database, which may have to be downloaded first, is asked for only when the
//! proxy has answered.

use std::future::Future;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use lb_api::methods::proxies::info::{ProxyCheck, ProxyFailure, ProxyProtocol};
use lb_geo::{GeoIpDb, IPV6_SERVICE, SYSTEM_SERVICES, exit_system};
use lb_profile_schema::Timestamp;
use lb_profile_schema::exit_system::ExitSystem;
use lb_profile_schema::resolved::Exit;
use lb_socks::{Address, Destination};
use lb_udp_relay::{UdpSupport, stun_servers};
use lb_upstream::{Upstream, UpstreamError};

use crate::route::{Asked, route_exit};

/// What every check uses.
#[derive(Debug, Clone)]
pub struct Setup {
    /// "What is my IP" services.
    pub services: Vec<String>,
    /// The service reached by an IPv6 address (empty: not asked).
    pub ipv6: String,
    /// The services that show a caller its TCP handshake (none: not asked).
    pub system: Vec<String>,
    /// What an earlier check saw: the system is not asked for again while the exit address is the same.
    pub known: Option<(Vec<IpAddr>, ExitSystem)>,
    /// STUN servers that tell the address datagrams leave from.
    pub stun: Vec<Destination>,
    /// Limit of each step.
    pub limit: Duration,
    /// Roots trusted for HTTPS services besides the system's (PEM).
    pub extra_roots: Vec<Vec<u8>>,
}

impl Setup {
    /// Checks with `services`, Cloudflare's STUN servers and 8 s per step.
    pub fn new(services: Vec<String>) -> Setup {
        Setup {
            services,
            ipv6: IPV6_SERVICE.into(),
            system: SYSTEM_SERVICES.map(String::from).to_vec(),
            known: None,
            stun: stun_servers(),
            limit: Duration::from_secs(8),
            extra_roots: Vec::new(),
        }
    }

    /// Checks with one service chosen by the caller and no other; `None` when it is not an `http` or `https` URL.
    pub fn asking(service: &str) -> Option<Setup> {
        let url = reqwest::Url::parse(service.trim()).ok()?;
        let usable = matches!(url.scheme(), "http" | "https") && url.has_host();
        usable.then(|| Setup {
            ipv6: String::new(),
            system: Vec::new(),
            ..Setup::new(vec![url.into()])
        })
    }
}

fn now() -> Timestamp {
    Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    )
}

/// The target of the first service (where latency is measured).
fn first_target(setup: &Setup) -> Option<Destination> {
    let url = reqwest::Url::parse(setup.services.first()?).ok()?;
    let host = url
        .host_str()?
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    let address = match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => Address::V4(ip),
        Ok(IpAddr::V6(ip)) => Address::V6(ip),
        Err(_) => Address::Domain(host),
    };
    Some(Destination {
        address,
        port: url.port_or_known_default()?,
    })
}

/// Why a check failed.
type Failure = (ProxyFailure, String);

/// Milliseconds until a connection through the proxy to the first service is open.
async fn latency(upstream: &dyn Upstream, setup: &Setup) -> Result<u32, Failure> {
    let target = first_target(setup)
        .ok_or_else(|| (ProxyFailure::NoExit, "no IP service to ask".to_string()))?;
    let started = Instant::now();
    match tokio::time::timeout(setup.limit, upstream.connect(&target)).await {
        Ok(Ok(_)) => Ok(u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX)),
        Ok(Err(error)) => Err((reason(&error), error.to_string())),
        Err(_) => Err((
            ProxyFailure::Unreachable,
            format!("no answer within {} s", setup.limit.as_secs()),
        )),
    }
}

fn reason(error: &UpstreamError) -> ProxyFailure {
    match error {
        UpstreamError::Unreachable(_) | UpstreamError::Timeout(_) | UpstreamError::Io(_) => {
            ProxyFailure::Unreachable
        }
        UpstreamError::Auth(_) => ProxyFailure::Auth,
        UpstreamError::Protocol(_) | UpstreamError::Tls(_) => ProxyFailure::Protocol,
        UpstreamError::Resolve(_) => ProxyFailure::Resolve,
        UpstreamError::Refused(_)
        | UpstreamError::Unreached(_)
        | UpstreamError::UdpUnsupported
        | UpstreamError::ResolveUnsupported => ProxyFailure::Refused,
    }
}

fn failed(checked_at: Timestamp, latency_ms: Option<u32>, (reason, error): Failure) -> ProxyCheck {
    ProxyCheck {
        ok: false,
        checked_at,
        latency_ms,
        exit: None,
        system: None,
        exit_after: None,
        exit_lasts_s: None,
        remote_dns: false,
        ipv6: false,
        reason: Some(reason),
        error: Some(error),
    }
}

/// The exit with its place, when the database knows it.
fn placed(ips: &[IpAddr], udp: bool, database: &GeoIpDb) -> Option<Exit> {
    let place = ips
        .iter()
        .find_map(|ip| database.lookup(*ip).ok().flatten())?;
    Some(Exit {
        ips: ips.to_vec(),
        country: place.country,
        city: place.city,
        udp,
    })
}

/// The system of the device behind `upstream`, when services for it are set.
async fn system_of(
    upstream: &Arc<dyn Upstream>,
    setup: &Setup,
    exits: &[IpAddr],
) -> Option<ExitSystem> {
    if let Some((_, system)) = setup.known.as_ref().filter(|(ips, _)| ips == exits) {
        return Some(*system);
    }
    exit_system(
        upstream.clone(),
        &setup.system,
        &setup.extra_roots,
        setup.limit,
    )
    .await
}

/// Checks the proxy behind `upstream` (of `protocol`); `database` is the GeoIP database (no place without one).
pub async fn check(
    upstream: Arc<dyn Upstream>,
    protocol: ProxyProtocol,
    setup: &Setup,
    database: impl Future<Output = Option<Arc<GeoIpDb>>>,
) -> ProxyCheck {
    let checked_at = now();
    let asked = Asked {
        services: &setup.services,
        ipv6: &setup.ipv6,
        extra_roots: &setup.extra_roots,
        limit: setup.limit,
        stun: &setup.stun,
        udp_limit: setup.limit,
    };
    let (opened, found) = tokio::join!(
        latency(upstream.as_ref(), setup),
        route_exit(&upstream, asked)
    );
    let (exit, udp) = match found {
        Ok(found) => found,
        // The connection's own error says more than "no service answered".
        Err(e) => {
            let latency_ms = opened.as_ref().ok().copied();
            let failure = opened
                .err()
                .unwrap_or_else(|| (ProxyFailure::NoExit, e.to_string()));
            return failed(checked_at, latency_ms, failure);
        }
    };
    let system = system_of(&upstream, setup, &exit.ips).await;
    let udp = udp == UdpSupport::Works;
    let database = database.await;
    ProxyCheck {
        ok: true,
        checked_at,
        latency_ms: opened.ok(),
        exit: database.and_then(|database| placed(&exit.ips, udp, &database)),
        system,
        exit_after: None,
        exit_lasts_s: None,
        remote_dns: protocol != ProxyProtocol::Socks4,
        ipv6: exit.ips.iter().any(IpAddr::is_ipv6),
        reason: None,
        error: None,
    }
}
