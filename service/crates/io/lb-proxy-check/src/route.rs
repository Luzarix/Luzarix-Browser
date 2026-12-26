//! Where a route leaves: the exit addresses of its connections and whether datagrams leave from there too, asked for
//! together.
//!
//! A provider may move an idle session to another exit with its first UDP association, because the device it gave the
//! session carries no UDP (2026-12-25: 5 of 8 idle sessions of one provider, at the very association; connections
//! alone moved none). Asked before it, the exit would be an address the profile never uses again. So the answers are
//! compared, and connections are asked once more when datagrams leave from elsewhere; both, when they still differ: the
//! session moved again in between.

use std::sync::Arc;
use std::time::Duration;

use lb_geo::{ExitIps, GeoResult, exit_ips};
use lb_socks::Destination;
use lb_udp_relay::{UdpExit, UdpSupport, udp_exit};
use lb_upstream::Upstream;

/// Who is asked, and for how long.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// "What is my IP" services.
    pub services: &'a [String],
    /// Roots trusted for HTTPS services besides the system's (PEM).
    pub extra_roots: &'a [Vec<u8>],
    /// Limit of the services.
    pub limit: Duration,
    /// STUN servers that tell the address datagrams leave from.
    pub stun: &'a [Destination],
    /// Limit of the STUN servers.
    pub udp_limit: Duration,
}

/// The exit of `upstream` and its UDP; an error when no service answers, without waiting for UDP then.
pub async fn route_exit(
    upstream: &Arc<dyn Upstream>,
    asked: Asked<'_>,
) -> GeoResult<(ExitIps, UdpSupport)> {
    let connections = || {
        exit_ips(
            upstream.clone(),
            asked.services,
            asked.extra_roots,
            asked.limit,
        )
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
