//! Whether this computer reaches the internet over IPv6, decided as Chrome decides it: the system is asked for the
//! address it would use towards a public server. Nothing is sent.

use std::net::{Ipv6Addr, SocketAddr, UdpSocket};

/// Google's public name server, which Chrome takes for this question.
const PUBLIC: Ipv6Addr = Ipv6Addr::new(0x2001, 0x4860, 0x4860, 0, 0, 0, 0, 0x8888);

/// Whether there is a way to the internet over IPv6 now.
pub(crate) fn has_ipv6() -> bool {
    let used = || {
        let socket = UdpSocket::bind((Ipv6Addr::UNSPECIFIED, 0))?;
        socket.connect((PUBLIC, 443))?;
        socket.local_addr()
    };
    matches!(used(), Ok(SocketAddr::V6(own)) if is_public(*own.ip()))
}

/// An address of the home network alone, or of a Teredo tunnel, does not count.
fn is_public(own: Ipv6Addr) -> bool {
    let teredo = own.segments()[..2] == [0x2001, 0];
    !own.is_unicast_link_local() && !own.is_loopback() && !own.is_unspecified() && !teredo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_that_lead_nowhere_do_not_count() {
        for (address, counts) in [
            ("2001:db8::7", true),
            ("2a02:908::1", true),
            ("fe80::1", false),
            ("2001:0:53aa::1", false),
            ("::1", false),
            ("::", false),
        ] {
            let own: Ipv6Addr = address.parse().expect("address");
            assert_eq!(is_public(own), counts, "{address}");
        }
    }
}
