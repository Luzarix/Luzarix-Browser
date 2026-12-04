//! Whether an upstream really relays UDP: open an association, send one datagram to a UDP server that answers
//! (by default a STUN Binding Request, RFC 8489) and wait for any reply. Many proxies accept UDP ASSOCIATE but relay
//! nothing; only an answer counts.

use std::time::Duration;

use lb_socks::Destination;
use lb_upstream::{Upstream, UpstreamError};

/// What the probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdpSupport {
    /// A datagram went out and an answer came back.
    Works,
    /// The protocol carries no UDP, or the proxy refused the association.
    Unsupported(String),
    /// The association opened but no answer came back in time.
    Silent,
}

/// A STUN Binding Request with a fixed transaction id (any STUN server answers it).
pub fn stun_binding_request() -> [u8; 20] {
    let mut request = [0u8; 20];
    request[1] = 0x01; // type 0x0001: Binding Request; length 0
    request[4..8].copy_from_slice(&0x2112_A442u32.to_be_bytes()); // magic cookie
    request[8..20].copy_from_slice(b"luzarix-prob");
    request
}

/// Sends `datagram` to `server` through `upstream` and waits up to `limit` for an answer.
pub async fn has_udp(
    upstream: &dyn Upstream,
    server: &Destination,
    datagram: &[u8],
    limit: Duration,
) -> UdpSupport {
    if !upstream.carries_udp() {
        return UdpSupport::Unsupported(UpstreamError::UdpUnsupported.to_string());
    }
    let association = match tokio::time::timeout(limit, upstream.associate()).await {
        Ok(Ok(association)) => association,
        Ok(Err(e)) => return UdpSupport::Unsupported(e.to_string()),
        Err(_) => return UdpSupport::Silent,
    };
    let mut scratch = Vec::new();
    if association
        .send(server, datagram, &mut scratch)
        .await
        .is_err()
    {
        return UdpSupport::Silent;
    }
    let mut buffer = vec![0u8; 2048];
    match tokio::time::timeout(limit, association.recv(&mut buffer)).await {
        Ok(Ok(_)) => UdpSupport::Works,
        _ => UdpSupport::Silent,
    }
}
