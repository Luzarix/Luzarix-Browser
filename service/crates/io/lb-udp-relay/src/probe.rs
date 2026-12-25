//! Whether an upstream really relays UDP, and from which address: open an association, ask STUN servers for the
//! address they see (Binding Request, RFC 8489) and wait for an answer. Many proxies accept UDP ASSOCIATE but relay
//! nothing; only an answer counts. Some send datagrams out from another address than connections; at home both leave
//! from one, and a site compares the address of HTTP/3 or WebRTC with that of a page.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use lb_socks::{Address, Destination};
use lb_upstream::{UdpAssociation, Upstream, UpstreamError};
use tokio::time::{Instant, timeout_at};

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

/// STUN's magic cookie.
const COOKIE: [u8; 4] = [0x21, 0x12, 0xA4, 0x42];

/// Bytes of a STUN message's header, and of a request without attributes.
const HEADER: usize = 20;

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

/// A Binding Request with a random transaction id, as every WebRTC client sends it.
fn binding_request() -> [u8; HEADER] {
    let mut request = [0u8; HEADER];
    request[1] = 0x01; // type 0x0001: Binding Request; length 0
    request[4..8].copy_from_slice(&COOKIE);
    // Without randomness of the system the id stays zero: still a valid request.
    let _ = getrandom::fill(&mut request[8..]);
    request
}

/// The address in a Binding Response to `request`; `None` for anything else.
fn seen_address(request: &[u8; HEADER], answer: &[u8]) -> Option<IpAddr> {
    if answer.len() < HEADER || answer[..2] != [0x01, 0x01] || answer[4..HEADER] != request[4..] {
        return None;
    }
    let mut rest = &answer[HEADER..];
    while rest.len() >= 4 {
        let kind = u16::from_be_bytes([rest[0], rest[1]]);
        let size = usize::from(u16::from_be_bytes([rest[2], rest[3]]));
        let value = rest.get(4..4 + size)?;
        match kind {
            0x0020 => return address_of(value, &request[4..]),
            0x0001 => return address_of(value, &[0; 16]),
            _ => {}
        }
        rest = rest.get(4 + size.next_multiple_of(4)..).unwrap_or_default();
    }
    None
}

/// The address of a (XOR-)MAPPED-ADDRESS attribute, freed of `mask`.
fn address_of(value: &[u8], mask: &[u8]) -> Option<IpAddr> {
    let clear = |at: usize| value.get(4 + at).map(|byte| byte ^ mask[at]);
    match value.get(1)? {
        1 => {
            let bytes: Option<Vec<u8>> = (0..4).map(clear).collect();
            Some(Ipv4Addr::from(<[u8; 4]>::try_from(bytes?).ok()?).into())
        }
        2 => {
            let bytes: Option<Vec<u8>> = (0..16).map(clear).collect();
            Some(Ipv6Addr::from(<[u8; 16]>::try_from(bytes?).ok()?).into())
        }
        _ => None,
    }
}

/// Asks `servers` in turn through `upstream`, for `limit` at most, and compares the address they see with `exits`, the
/// addresses connections leave from (of the same family; none known: any address will do).
pub async fn has_udp(
    upstream: &dyn Upstream,
    servers: &[Destination],
    exits: &[IpAddr],
    limit: Duration,
) -> UdpSupport {
    if !upstream.carries_udp() {
        return UdpSupport::Unsupported(UpstreamError::UdpUnsupported.to_string());
    }
    let until = Instant::now() + limit;
    let association = match timeout_at(until, upstream.associate()).await {
        Ok(Ok(association)) => association,
        Ok(Err(e)) => return UdpSupport::Unsupported(e.to_string()),
        Err(_) => return UdpSupport::Silent,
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
            return judged(address, exits);
        }
        if Instant::now() >= until {
            break;
        }
        wait *= 2;
    }
    UdpSupport::Silent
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

    fn response(request: &[u8; HEADER], attributes: &[u8]) -> Vec<u8> {
        let mut answer = request.to_vec();
        answer[..2].copy_from_slice(&[0x01, 0x01]);
        answer[3] = attributes.len() as u8;
        answer.extend_from_slice(attributes);
        answer
    }

    #[test]
    fn the_address_is_read_after_other_attributes() {
        let request = binding_request();
        // SOFTWARE of three bytes (padded to four), then XOR-MAPPED-ADDRESS of 192.0.2.10.
        let mut attributes = vec![
            0x80, 0x22, 0, 3, b'a', b'b', b'c', 0, 0, 0x20, 0, 8, 0, 1, 7, 7,
        ];
        attributes.extend([192 ^ 0x21, 0x12, 2 ^ 0xA4, 10 ^ 0x42]);
        let answer = response(&request, &attributes);
        assert_eq!(
            seen_address(&request, &answer),
            "192.0.2.10".parse::<IpAddr>().ok()
        );
        assert_eq!(seen_address(&binding_request(), &answer), None, "not ours");
        assert_eq!(
            seen_address(&request, &answer[..answer.len() - 1]),
            None,
            "cut"
        );
    }

    #[test]
    fn an_ipv6_address_and_a_plain_one_are_read() {
        let request = binding_request();
        let address: Ipv6Addr = "2001:db8::7".parse().expect("address");
        let mut attributes = vec![0, 0x20, 0, 20, 0, 2, 7, 7];
        let masked = address.octets().into_iter().zip(&request[4..]);
        attributes.extend(masked.map(|(byte, mask)| byte ^ mask));
        assert_eq!(
            seen_address(&request, &response(&request, &attributes)),
            Some(address.into())
        );
        let plain = [0, 1, 0, 8, 0, 1, 7, 7, 192, 0, 2, 11];
        assert_eq!(
            seen_address(&request, &response(&request, &plain)),
            "192.0.2.11".parse().ok()
        );
    }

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

    #[test]
    fn two_requests_have_nothing_in_common_that_names_this_program() {
        assert_ne!(binding_request()[8..], binding_request()[8..]);
    }
}
