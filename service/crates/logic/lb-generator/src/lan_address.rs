//! The local network address of a profile's device: what a page's WebRTC shows once the microphone or the camera is
//! allowed (docs/reference/network.md "QUIC and WebRTC"). One address for every profile would tie them together, so each gets
//! its own from its seed, in a network and an address pool a home router hands out by default.

use std::net::Ipv4Addr;

use lb_profile_schema::Seed;

use crate::random::Draws;

/// A router's network (/24), its default pool of addresses and how common it is.
struct Pool {
    network: [u8; 3],
    first: u32,
    last: u32,
    weight: f64,
}

const fn pool(network: [u8; 3], first: u32, last: u32, weight: f64) -> Pool {
    Pool {
        network,
        first,
        last,
        weight,
    }
}

/// Default pools of widespread home routers.
const POOLS: [Pool; 7] = [
    // Netgear, older TP-Link, many providers' boxes.
    pool([192, 168, 1], 2, 254, 30.0),
    // Linksys, older TP-Link: from .100 on.
    pool([192, 168, 1], 100, 149, 14.0),
    // TP-Link, D-Link, Tenda.
    pool([192, 168, 0], 100, 199, 32.0),
    // ASUS.
    pool([192, 168, 50], 2, 254, 8.0),
    // Huawei and ZTE provider boxes.
    pool([192, 168, 100], 2, 254, 6.0),
    // Xiaomi.
    pool([192, 168, 31], 2, 254, 5.0),
    // Xfinity, Apple.
    pool([10, 0, 0], 2, 254, 5.0),
];

/// The address of the profile with `seed`, the same on every computer.
pub fn lan_address(seed: &Seed) -> Ipv4Addr {
    let mut draws = Draws::new(seed, "lan_address");
    let index = draws.weighted(&POOLS.map(|p| p.weight)).unwrap_or(0);
    let Pool {
        network: [a, b, c],
        first,
        last,
        ..
    } = POOLS[index];
    Ipv4Addr::new(a, b, c, draws.between(first, last) as u8)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn a_profile_keeps_its_address() {
        let seed = Seed::from_bytes([7; Seed::LEN]);
        assert_eq!(lan_address(&seed), lan_address(&seed));
    }

    #[test]
    fn profiles_get_different_addresses_of_home_networks() {
        let addresses: Vec<Ipv4Addr> = (0..200u8)
            .map(|n| lan_address(&Seed::from_bytes([n; Seed::LEN])))
            .collect();
        assert!(addresses.iter().all(Ipv4Addr::is_private));
        assert!(addresses.iter().all(|a| (2..=254).contains(&a.octets()[3])));
        let different: BTreeSet<Ipv4Addr> = addresses.iter().copied().collect();
        assert!(different.len() > 150, "{} of 200", different.len());
        let networks: BTreeSet<[u8; 3]> = addresses
            .iter()
            .map(|a| [a.octets()[0], a.octets()[1], a.octets()[2]])
            .collect();
        assert!(networks.len() >= 5, "{networks:?}");
    }
}
