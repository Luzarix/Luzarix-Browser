//! One proxy: the latency of a connection through it, its exit addresses (several services, majority vote), the
//! place of the exit in the GeoIP database, UDP (one datagram answered through it), remote DNS and IPv6. The
//! database, which may have to be downloaded first, is asked for only when the proxy has answered.

use std::future::Future;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use lb_api::methods::proxies::info::{ProxyCheck, ProxyFailure, ProxyProtocol};
use lb_geo::{GeoIpDb, exit_ips};
use lb_profile_schema::Timestamp;
use lb_profile_schema::resolved::Exit;
use lb_socks::{Address, Destination};
use lb_udp_relay::probe::stun_binding_request;
use lb_udp_relay::{UdpSupport, has_udp};
use lb_upstream::{Upstream, UpstreamError};

/// What every check uses.
#[derive(Debug, Clone)]
pub struct Setup {
    /// "What is my IP" services.
    pub services: Vec<String>,
    /// A UDP server that answers the probe datagram (a STUN server).
    pub udp_server: Destination,
    /// The probe datagram.
    pub udp_probe: Vec<u8>,
    /// Limit of each step.
    pub limit: Duration,
    /// Roots trusted for HTTPS services besides the system's (PEM).
    pub extra_roots: Vec<Vec<u8>>,
}

impl Setup {
    /// Checks with `services`, Cloudflare's STUN server and 8 s per step.
    pub fn new(services: Vec<String>) -> Setup {
        Setup {
            services,
            udp_server: Destination {
                address: Address::Domain("stun.cloudflare.com".into()),
                port: 3478,
            },
            udp_probe: stun_binding_request().to_vec(),
            limit: Duration::from_secs(8),
            extra_roots: Vec::new(),
        }
    }

    /// Checks with one service chosen by the caller; `None` when it is not an `http` or `https` URL.
    pub fn asking(service: &str) -> Option<Setup> {
        let url = reqwest::Url::parse(service.trim()).ok()?;
        let usable = matches!(url.scheme(), "http" | "https") && url.has_host();
        usable.then(|| Setup::new(vec![url.into()]))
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

/// Checks the proxy behind `upstream` (of `protocol`); `database` is the GeoIP database (no place without one).
pub async fn check(
    upstream: Arc<dyn Upstream>,
    protocol: ProxyProtocol,
    setup: &Setup,
    database: impl Future<Output = Option<Arc<GeoIpDb>>>,
) -> ProxyCheck {
    let checked_at = now();
    let (opened, found) = tokio::join!(
        latency(upstream.as_ref(), setup),
        exit_ips(
            upstream.clone(),
            &setup.services,
            &setup.extra_roots,
            setup.limit
        )
    );
    let exit = match found {
        Ok(exit) => exit,
        // The connection's own error says more than "no service answered".
        Err(e) => {
            let latency_ms = opened.as_ref().ok().copied();
            let failure = opened
                .err()
                .unwrap_or_else(|| (ProxyFailure::NoExit, e.to_string()));
            return failed(checked_at, latency_ms, failure);
        }
    };
    let udp = upstream.carries_udp()
        && has_udp(
            upstream.as_ref(),
            &setup.udp_server,
            &setup.udp_probe,
            setup.limit,
        )
        .await
            == UdpSupport::Works;
    let database = database.await;
    ProxyCheck {
        ok: true,
        checked_at,
        latency_ms: opened.ok(),
        exit: database.and_then(|database| placed(&exit.ips, udp, &database)),
        remote_dns: protocol != ProxyProtocol::Socks4,
        ipv6: exit.ips.iter().any(IpAddr::is_ipv6),
        reason: None,
        error: None,
    }
}
