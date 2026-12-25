//! The DNS over HTTPS resolver (RFC 8484) that a route's DNS endpoint asks through the route.

use std::net::Ipv4Addr;

use lb_socks::{Address, Destination};

/// Where the queries go. The default is a public resolver, as many devices use one; tests name their own.
#[derive(Debug, Clone)]
pub struct Resolver {
    /// Its addresses, the targets of the route's tunnel: the first, and the next when one does not answer.
    pub addresses: Vec<Destination>,
    /// Its name: TLS and the `Host` header.
    pub name: String,
    /// The path of its DNS over HTTPS service.
    pub path: String,
    /// Roots (PEM) trusted besides the system's.
    pub extra_roots: Vec<Vec<u8>>,
}

impl Default for Resolver {
    fn default() -> Resolver {
        Resolver {
            addresses: [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)]
                .map(|ip| Destination {
                    address: Address::V4(ip),
                    port: 443,
                })
                .to_vec(),
            name: "cloudflare-dns.com".into(),
            path: "/dns-query".into(),
            extra_roots: Vec::new(),
        }
    }
}
