//! SOCKS5 (RFC 1928) and its username / password sub-negotiation (RFC 1929).

pub mod auth;
pub mod greeting;
pub mod reply;
pub mod request;
pub mod udp_datagram;

/// The version byte of SOCKS5.
pub const VERSION: u8 = 5;
