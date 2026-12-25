//! The two STUN messages the probe needs (RFC 8489): the Binding Request and the address in its answer.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// STUN's magic cookie.
const COOKIE: [u8; 4] = [0x21, 0x12, 0xA4, 0x42];

/// Bytes of a STUN message's header, and of a request without attributes.
pub(crate) const HEADER: usize = 20;

/// A Binding Request with a random transaction id, as every WebRTC client sends it.
pub(crate) fn binding_request() -> [u8; HEADER] {
    let mut request = [0u8; HEADER];
    request[1] = 0x01; // type 0x0001: Binding Request; length 0
    request[4..8].copy_from_slice(&COOKIE);
    // Without randomness of the system the id stays zero: still a valid request.
    let _ = getrandom::fill(&mut request[8..]);
    request
}

/// The address in a Binding Response to `request`; `None` for anything else.
pub(crate) fn seen_address(request: &[u8; HEADER], answer: &[u8]) -> Option<IpAddr> {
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
    fn two_requests_have_nothing_in_common_that_names_this_program() {
        assert_ne!(binding_request()[8..], binding_request()[8..]);
    }
}
