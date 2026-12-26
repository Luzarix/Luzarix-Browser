//! Where a route leaves: the exit addresses of its connections and whether datagrams leave from there too, asked for
//! together.
//!
//! The exit has an IPv6 address only when connections to IPv6 addresses open: many proxies relay datagrams over IPv6 and
//! refuse such connections (2026-12-26: 13 of 13 of one provider), and at home there is no one without the other.
//!
//! A provider may move an idle session to another exit with its first UDP association, because the device it gave the
//! session carries no UDP (2026-12-25: 5 of 8 idle sessions of one provider, at the very association; connections
//! alone moved none). Asked before it, the exit would be an address the profile never uses again. So the answers are
//! compared, and connections are asked once more when datagrams leave from elsewhere; both, when they still differ: the
//! session moved again in between.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use lb_geo::{ExitIps, GeoResult, exit_ips, exit_ipv6};
use lb_socks::Destination;
use lb_udp_relay::{UdpExit, UdpSupport, udp_exit};
use lb_upstream::Upstream;

/// Who is asked, and for how long.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// "What is my IP" services.
    pub services: &'a [String],
    /// The service reached by an IPv6 address (empty: not asked).
    pub ipv6: &'a str,
    /// Roots trusted for HTTPS services besides the system's (PEM).
    pub extra_roots: &'a [Vec<u8>],
    /// Limit of the services.
    pub limit: Duration,
    /// STUN servers that tell the address datagrams leave from.
    pub stun: &'a [Destination],
    /// Limit of the STUN servers.
    pub udp_limit: Duration,
}

/// How long the way over IPv6 is waited for: a proxy that has none says so at once or never.
const IPV6: Duration = Duration::from_secs(3);

/// `exit` with `six` as its IPv6 address. What a service told that the proxy looked up by name does not count, unless
/// there is no other address.
fn with_ipv6(mut exit: ExitIps, six: Option<IpAddr>) -> ExitIps {
    if six.is_some() || exit.ips.iter().any(IpAddr::is_ipv4) {
        exit.ips.retain(IpAddr::is_ipv4);
        exit.ips.extend(six);
    }
    exit
}

/// The exit of `upstream` and its UDP; an error when no service answers, without waiting for UDP then.
pub async fn route_exit(
    upstream: &Arc<dyn Upstream>,
    asked: Asked<'_>,
) -> GeoResult<(ExitIps, UdpSupport)> {
    let (services, roots) = (asked.services, asked.extra_roots);
    let connections = || async {
        let six = exit_ipv6(upstream.clone(), asked.ipv6, roots, asked.limit.min(IPV6));
        let (exit, six) = tokio::join!(
            exit_ips(upstream.clone(), services, roots, asked.limit),
            six
        );
        exit.map(|exit| with_ipv6(exit, six))
    };
    let datagrams = || async { Ok(udp_exit(upstream.as_ref(), asked.stun, asked.udp_limit).await) };
    let differ = |exit: &ExitIps, udp: &UdpExit| {
        matches!(udp.clone().beside(&exit.ips), UdpSupport::Elsewhere(_))
    };
    let (mut exit, mut udp): (ExitIps, UdpExit) = tokio::try_join!(connections(), datagrams())?;
    if differ(&exit, &udp) {
        exit = connections().await.unwrap_or(exit);
    }
    if differ(&exit, &udp)
        && let Ok(again) = tokio::try_join!(connections(), datagrams())
    {
        (exit, udp) = again;
    }
    let support = udp.beside(&exit.ips);
    Ok((exit, support))
}
