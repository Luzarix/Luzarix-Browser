//! Limits of the gateway.

use std::time::Duration;

/// Limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Open sessions of the whole gateway; further connections are closed at once.
    pub sessions: usize,
    /// Time the engine has for its SOCKS5 greeting, login and request.
    pub handshake: Duration,
    /// Copy buffer of each direction of a session (allocated once per session).
    pub buffer: usize,
    /// A UDP association ends after this long without a datagram either way.
    pub udp_idle: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            sessions: 8_192,
            handshake: Duration::from_secs(10),
            buffer: 64 * 1024,
            udp_idle: Duration::from_secs(300),
        }
    }
}
