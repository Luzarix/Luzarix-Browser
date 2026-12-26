//! Whether an upstream really relays UDP, and from which address: open an association, ask STUN servers for the
//! address they see (Binding Request, RFC 8489) and wait for an answer. Many proxies accept UDP ASSOCIATE but relay
//! nothing; only an answer counts. Some send datagrams out from another address than connections; at home both leave
//! from one, and a site compares the address of HTTP/3 or WebRTC with that of a page.

use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use lb_socks::{Address, Destination};
use lb_upstream::{UdpAssociation, Upstream, UpstreamError};
use tokio::time::{Instant, timeout_at};

use crate::stun::{HEADER, binding_request, seen_address};

/// Where datagrams through an upstream leave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdpExit {
    /// From this address.
    At(IpAddr),
    /// The protocol carries no UDP, or the proxy refused the association.
    Unsupported(String),
    /// The association opened but no answer came back in time.
    Silent,
}

impl UdpExit {
    /// Compares it with `exits`, the addresses connections leave from (of the same family; none known: any address will
    /// do).
    pub fn beside(self, exits: &[IpAddr]) -> UdpSupport {
        match self {
            UdpExit::At(address) => judged(address, exits),
            UdpExit::Unsupported(why) => UdpSupport::Unsupported(why),
            UdpExit::Silent => UdpSupport::Silent,
        }
    }
}

/// What the probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdpSupport {
    /// Datagrams are carried and leave from one of the exit's addresses.
    Works,
    /// Datagrams are carried but leave from this address, which is not the one connections leave from.
    Elsewhere(IpAddr),
    /// The protocol carries no UDP, or the proxy refused the association.
    Unsupported(String),
    /// The association opened but no answer came back in time.
    Silent,
}

/// A datagram may be lost on any line: it is sent again after this long, then after twice as long, and so on.
const AGAIN: Duration = Duration::from_millis(500);

/// Cloudflare's STUN server: its two addresses, as the engine always names its peers by address and some proxies carry
/// datagrams to nothing else, then its name, should the addresses change.
pub fn stun_servers() -> Vec<Destination> {
    let addresses = [
        Address::V4(Ipv4Addr::new(141, 101, 90, 1)),
        Address::V4(Ipv4Addr::new(162, 159, 207, 1)),
        Address::Domain("stun.cloudflare.com".into()),
    ];
    addresses
        .into_iter()
        .map(|address| Destination {
            address,
            port: 3478,
        })
        .collect()
}

/// Asks `servers` ([`udp_exit`]) and compares the address they see with `exits` ([`UdpExit::beside`]).
pub async fn has_udp(
    upstream: &dyn Upstream,
    servers: &[Destination],
    exits: &[IpAddr],
    limit: Duration,
) -> UdpSupport {
    udp_exit(upstream, servers, limit).await.beside(exits)
}

/// Asks `servers` in turn through `upstream`, for `limit` at most, which address they see. An association that opens but
/// stays silent, or is refused, may have met a session on its way to another device: a second one is asked in the other
/// half of the time.
pub async fn udp_exit(
    upstream: &dyn Upstream,
    servers: &[Destination],
    limit: Duration,
) -> UdpExit {
    if !upstream.carries_udp() {
        return UdpExit::Unsupported(UpstreamError::UdpUnsupported.to_string());
    }
    let now = Instant::now();
    match through_one(upstream, servers, now + limit / 2).await {
        UdpExit::At(address) => UdpExit::At(address),
        UdpExit::Unsupported(_) | UdpExit::Silent => {
            through_one(upstream, servers, now + limit).await
        }
    }
}

/// The same through one association, until `until` at most.
async fn through_one(upstream: &dyn Upstream, servers: &[Destination], until: Instant) -> UdpExit {
    let association = match timeout_at(until, upstream.associate()).await {
        Ok(Ok(association)) => association,
        Ok(Err(e)) => return UdpExit::Unsupported(e.to_string()),
        Err(_) => return UdpExit::Silent,
    };
    let request = binding_request();
    let mut wait = AGAIN;
    for server in servers.iter().cycle() {
        // A server that cannot be asked (its name is not known) leaves the turn to the next one.
        let _ = timeout_at(
            until,
            association.send(server, &request, &mut Vec::with_capacity(64)),
        )
        .await;
        let turn = until.min(Instant::now() + wait);
        if let Ok(address) = timeout_at(turn, answered(&association, &request)).await {
            return UdpExit::At(address);
        }
        if Instant::now() >= until {
            break;
        }
        wait *= 2;
    }
    UdpExit::Silent
}

/// The address in the first answer to `request`.
async fn answered(association: &UdpAssociation, request: &[u8; HEADER]) -> IpAddr {
    let mut buffer = vec![0u8; 2048];
    loop {
        match association.recv(&mut buffer).await {
            Ok((_, payload)) => {
                if let Some(address) = seen_address(request, &buffer[payload]) {
                    return address;
                }
            }
            // The association has ended: no answer will come, the turn's time limit ends the wait.
            Err(_) => std::future::pending().await,
        }
    }
}

fn judged(address: IpAddr, exits: &[IpAddr]) -> UdpSupport {
    let mut family = exits
        .iter()
        .filter(|exit| exit.is_ipv4() == address.is_ipv4())
        .peekable();
    if family.peek().is_none() || family.any(|exit| *exit == address) {
        UdpSupport::Works
    } else {
        UdpSupport::Elsewhere(address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_same_family_is_compared() {
        let four: IpAddr = "192.0.2.10".parse().expect("address");
        let other: IpAddr = "192.0.2.11".parse().expect("address");
        let six: IpAddr = "2001:db8::7".parse().expect("address");
        assert_eq!(judged(four, &[six, four]), UdpSupport::Works);
        assert_eq!(judged(four, &[six]), UdpSupport::Works);
        assert_eq!(judged(four, &[]), UdpSupport::Works);
        assert_eq!(judged(four, &[other, six]), UdpSupport::Elsewhere(four));
    }
}
