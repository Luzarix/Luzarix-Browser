//! How the gateway reaches the internet for a profile: an [`Upstream`] opens TCP streams and UDP associations to
//! targets, directly ([`direct`]) or through a proxy ([`http_connect`] — HTTP and HTTPS, [`socks4`] — SOCKS4 and 4a,
//! [`socks5`] — with authentication and UDP ASSOCIATE). Target host names travel to the proxy unresolved; names are
//! resolved here only for the proxy server itself, in direct mode and for SOCKS4 ([`names`]).
//!
//! Target names are resolved by the resolver the caller chose for them — DNS over HTTPS ([`doh`]) in the service —
//! never by the system.
//!
//! [`proxy_url`] reads proxy addresses; [`for_proxy`] makes the connector of one.

#![forbid(unsafe_code)]

mod carrying;
pub mod dial;
pub mod direct;
pub mod dns_wire;
pub mod doh;
pub mod endpoint;
pub mod error;
pub mod http_connect;
pub mod names;
mod own_ipv6;
pub mod proxy_url;
mod ready;
pub mod select;
pub mod socks4;
pub mod socks5;
pub mod timeouts;
pub mod tls;
pub mod udp;
pub mod wire;

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use lb_socks::Destination;
use tokio::io::{AsyncRead, AsyncWrite};

pub use carrying::carrying;
pub use endpoint::{Credentials, Endpoint};
pub use error::{UpstreamError, UpstreamResult};
pub use names::{FixedNames, Resolve, Resolving, SystemNames, Unresolvable};
pub use select::{Settings, direct, for_proxy};
pub use timeouts::Timeouts;
pub use udp::UdpAssociation;

/// A byte stream to a target: plain TCP, or a tunnel inside TLS to an HTTPS proxy.
pub trait Stream: AsyncRead + AsyncWrite + Unpin + Send {}

impl<T: AsyncRead + AsyncWrite + Unpin + Send> Stream for T {}

/// An open stream to a target.
pub type Tunnel = Box<dyn Stream>;

/// A connection being opened.
pub type Connecting<'a> = Pin<Box<dyn Future<Output = UpstreamResult<Tunnel>> + Send + 'a>>;

/// A UDP association being opened.
pub type Associating<'a> =
    Pin<Box<dyn Future<Output = UpstreamResult<UdpAssociation>> + Send + 'a>>;

/// A way to the internet.
pub trait Upstream: Send + Sync + fmt::Debug {
    /// A TCP stream to `target`.
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a>;

    /// A UDP association; [`UpstreamError::UdpUnsupported`] when the protocol carries no UDP.
    fn associate(&self) -> Associating<'_>;

    /// Whether the protocol can carry UDP at all (whether a given proxy really relays it is probed by the relay).
    fn carries_udp(&self) -> bool;

    /// Whether targets with IPv6 addresses can be reached this way (whether a given proxy really reaches them is measured
    /// with its exit).
    fn carries_ipv6(&self) -> bool {
        true
    }

    /// Whether this way leads to targets on this computer. Through a proxy it does not: the proxy would look for them on
    /// its own computer.
    fn reaches_this_computer(&self) -> bool {
        false
    }

    /// The addresses of `host` as seen from this way out, for an engine that never resolves names itself (its UDP:
    /// QUIC, WebRTC). [`UpstreamError::ResolveUnsupported`] unless the way out resolves names.
    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        let _ = host;
        Box::pin(async { Err(UpstreamError::ResolveUnsupported) })
    }
}
