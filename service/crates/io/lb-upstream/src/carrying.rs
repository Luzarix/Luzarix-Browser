//! A way out used for less than its protocol could carry. Without UDP — the proxy relays none, or sends it from another
//! address than connections — the engine sees a network that blocks UDP, as many offices and hotels do. Without IPv6 it
//! sees a home that has IPv4 only: many proxies relay datagrams over IPv6 and refuse every connection, so a site would
//! meet an IPv6 address in WebRTC that no page ever comes from.

use std::io;
use std::sync::Arc;

use lb_socks::{Address, Destination};

use crate::{Associating, Connecting, Resolving, Upstream, UpstreamError};

#[derive(Debug)]
struct Carrying {
    way: Arc<dyn Upstream>,
    udp: bool,
    ipv6: bool,
}

/// `way` with UDP and with IPv6 only where asked for (and where its protocol has them).
pub fn carrying(way: Arc<dyn Upstream>, udp: bool, ipv6: bool) -> Arc<dyn Upstream> {
    if (udp || !way.carries_udp()) && (ipv6 || !way.carries_ipv6()) {
        return way;
    }
    Arc::new(Carrying { way, udp, ipv6 })
}

impl Upstream for Carrying {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        if !self.ipv6 && matches!(target.address, Address::V6(_)) {
            // At once, as a computer without IPv6 knows it.
            return Box::pin(async {
                Err(UpstreamError::Unreachable(
                    io::ErrorKind::NetworkUnreachable.into(),
                ))
            });
        }
        self.way.connect(target)
    }

    fn associate(&self) -> Associating<'_> {
        if !self.udp {
            return Box::pin(async { Err(UpstreamError::UdpUnsupported) });
        }
        self.way.associate()
    }

    fn carries_udp(&self) -> bool {
        self.udp && self.way.carries_udp()
    }

    fn carries_ipv6(&self) -> bool {
        self.ipv6 && self.way.carries_ipv6()
    }

    fn reaches_this_computer(&self) -> bool {
        self.way.reaches_this_computer()
    }

    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        self.way.resolve(host)
    }
}
