//! Where a profile's route leaves, asked before a run ([`super::exit_values`]): its addresses, whether it carries UDP,
//! and the place of the address.

use std::fmt;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use lb_gateway::Way;
use lb_geo::{ExitIps, IPV6_SERVICE, Located, locate};
use lb_profile_schema::{Profile, ProfileId};
use lb_proxy_check::{Asked, route_exit};
use lb_udp_relay::{UdpSupport, has_udp, stun_servers};
use lb_upstream::Upstream;

use super::geo::{database, exit_now, ip_services};
use crate::service::Service;

/// How long a start waits for a proxy whose exit is not known, and how often it asks again: a session that slept can
/// stay silent for longer than one try and answers the next (2026-12-26).
const MEASURE: Duration = Duration::from_secs(8);
const TRIES: u32 = 3;

/// The same for an exit of Tor, which is slower; one that does not answer is left for another ([`super::tor_exit`]).
const MEASURE_IN_TOR: Duration = Duration::from_secs(20);
const TRIES_IN_TOR: u32 = 1;

const PAUSE: Duration = Duration::from_secs(1);

/// How long a start waits for a datagram through a route: some proxies accept UDP and relay nothing. The first
/// association of an idle session was answered within 0.6 s mostly, once in 2.6 s (40 sessions, 2026-12-25); a run that
/// begins without UDP stays without it.
pub(super) const UDP: Duration = Duration::from_secs(6);

/// How often a start that waits looks whether it was called off.
const LOOK_FOR_STOP: Duration = Duration::from_millis(200);

/// Why the values of an exit are not known.
#[derive(Debug)]
pub(super) enum Unknown {
    /// Tor has no circuit for the profile: nothing would open.
    Closed(String),
    /// The proxy answered none of the tries.
    Silent(String),
    /// The profile was stopped while its proxy was asked.
    Stopped,
    /// The route leaves somewhere; where is not known.
    Place(String),
}

impl fmt::Display for Unknown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed(why) | Self::Silent(why) | Self::Place(why) => f.write_str(why),
            Self::Stopped => f.write_str("the start was called off"),
        }
    }
}

impl From<String> for Unknown {
    fn from(why: String) -> Unknown {
        Unknown::Place(why)
    }
}

/// Asks where the route leaves, whether it carries UDP, and looks the place up.
pub(super) async fn measure(
    service: &Service,
    profile: &Profile,
    way: &Way,
) -> Result<Located, Unknown> {
    let Way::Upstream(upstream) = way else {
        return Err(Unknown::Place("the route is blocked".into()));
    };
    let (exit, udp) = if profile.network.route.is_direct() {
        (exit_now(service, way).await?, UdpSupport::Works)
    } else {
        tokio::select! {
            found = asked_exit(service, profile, upstream) => found?,
            () = called_off(service, &profile.id) => return Err(Unknown::Stopped),
        }
    };
    if let UdpSupport::Elsewhere(_) = udp {
        tracing::warn!(profile = %profile.id.0, "the proxy sends UDP from another address: UDP stays off");
    }
    let database = database(service, &service.settings()).await?;
    // Silence is taken for no: the next start looks again.
    let udp = udp == UdpSupport::Works;
    let located = locate(&exit, &database, udp, &profile.noise.seed);
    located.map_err(|e| Unknown::Place(e.to_string()))
}

/// The exit of a profile's proxy or of its way through Tor, asked for several times.
async fn asked_exit(
    service: &Service,
    profile: &Profile,
    upstream: &Arc<dyn Upstream>,
) -> Result<(ExitIps, UdpSupport), Unknown> {
    let services = ip_services(&service.settings());
    let stun = stun_servers();
    let (limit, tries) = match profile.network.route.tor() {
        Some(_) => (MEASURE_IN_TOR, TRIES_IN_TOR),
        None => (MEASURE, TRIES),
    };
    let asked = Asked {
        services: &services,
        ipv6: IPV6_SERVICE,
        extra_roots: &[],
        limit,
        stun: &stun,
        udp_limit: UDP,
    };
    for _ in 1..tries {
        match route_exit(upstream, asked).await {
            Ok(found) => return Ok(found),
            Err(problem) => {
                tracing::info!(profile = %profile.id.0, %problem, "the proxy is asked again");
                tokio::time::sleep(PAUSE).await;
            }
        }
    }
    let last = route_exit(upstream, asked).await;
    last.map_err(|problem| Unknown::Silent(problem.to_string()))
}

/// Until the profile's stop begins.
async fn called_off(service: &Service, id: &ProfileId) {
    while !service.runtime.is_stopping(id) {
        tokio::time::sleep(LOOK_FOR_STOP).await;
    }
}

/// Whether the route carries UDP as a home connection does. Without a proxy it goes out directly; through one only an
/// answer proves it. Datagrams that leave from another address than connections are no use: HTTP/3 and WebRTC would show
/// a site a second address.
pub(super) async fn carries_udp(
    profile: &Profile,
    upstream: &Arc<dyn Upstream>,
    exits: &[IpAddr],
    limit: Duration,
) -> UdpSupport {
    if profile.network.route.is_direct() {
        return UdpSupport::Works;
    }
    has_udp(upstream.as_ref(), &stun_servers(), exits, limit).await
}
