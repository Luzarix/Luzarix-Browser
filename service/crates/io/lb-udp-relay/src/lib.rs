//! UDP for the engine. Every UDP socket of the engine (QUIC, WebRTC) is a SOCKS5 UDP ASSOCIATE with the gateway:
//! the engine sends datagrams wrapped in the RFC 1928 header to a relay socket on `127.0.0.1` ([`engine_side`]);
//! [`pump`] moves them through the route's upstream association (a SOCKS5 proxy's relay, or direct) and back. The
//! datagrams are opaque: QUIC and WebRTC look the same here. An association lives while the engine's control
//! connection and the upstream association are open and traffic flows ([`pump::Lifetime`]). [`probe`] finds out
//! whether an upstream really relays UDP.

#![forbid(unsafe_code)]

pub mod engine_side;
pub mod probe;
pub mod pump;
mod stun;

pub use engine_side::EngineSide;
pub use probe::{UdpExit, UdpSupport, has_udp, stun_servers, udp_exit};
pub use pump::{Lifetime, pump};

/// Where relayed bytes are counted.
pub trait Meter: Send + Sync {
    /// Payload bytes from the engine to the internet.
    fn sent(&self, bytes: u64);
    /// Payload bytes from the internet to the engine.
    fn received(&self, bytes: u64);
}
