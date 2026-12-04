//! SOCKS5 (RFC 1928) and its username / password sub-negotiation (RFC 1929).

pub mod auth;
pub mod greeting;
pub mod reply;
pub mod request;
pub mod udp_datagram;

pub use auth::{AuthStatus, UserPass};
pub use greeting::{Greeting, Method, MethodSelection};
pub use reply::{Reply, ReplyCode};
pub use request::{Command, Request};
pub use udp_datagram::UdpHeader;

/// The version byte of SOCKS5.
pub const VERSION: u8 = 5;
