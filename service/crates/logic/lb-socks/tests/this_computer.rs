//! Which hosts are the computer itself.

use std::net::IpAddr;

use lb_socks::Address;
use lb_socks::address::is_localhost;

fn ip(text: &str) -> Address {
    match text.parse().expect("an address") {
        IpAddr::V4(ip) => Address::V4(ip),
        IpAddr::V6(ip) => Address::V6(ip),
    }
}

#[test]
fn loopback_and_unspecified_addresses_are_this_computer_in_every_form() {
    for own in [
        "127.0.0.1",
        "127.255.255.254",
        "0.0.0.0",
        "::1",
        "::",
        "::ffff:127.0.0.1",
        "::ffff:0.0.0.0",
    ] {
        assert!(ip(own).is_this_computer(), "{own}");
        assert!(Address::Domain(own.into()).is_this_computer(), "name {own}");
    }
    for other in [
        "10.0.0.1",
        "192.168.1.1",
        "169.254.1.1",
        "128.0.0.1",
        "fe80::1",
        "::2",
        "::ffff:10.0.0.1",
    ] {
        assert!(!ip(other).is_this_computer(), "{other}");
    }
}

#[test]
fn localhost_and_the_names_under_it_are_this_computer() {
    for own in ["localhost", "LOCALHOST", "localhost.", "a.b.localhost"] {
        assert!(is_localhost(own), "{own}");
        assert!(Address::Domain(own.into()).is_this_computer(), "{own}");
    }
    for other in [
        "localhost.example",
        "notlocalhost",
        "localhost..",
        "local",
        ".",
    ] {
        assert!(
            !Address::Domain(other.into()).is_this_computer(),
            "{other:?}"
        );
    }
}
