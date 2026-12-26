//! UDP: through a SOCKS5 relay both ways and directly; proxy types without UDP say so.

mod common;

use std::time::Duration;

use common::{ECHO, address, by_ip, by_name, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_socks::Destination;
use lb_test_proxies::echo::udp_echo;
use lb_test_proxies::http::http_proxy;
use lb_test_proxies::socks4::socks4_proxy;
use lb_test_proxies::socks5::socks5_proxy;
use lb_upstream::{UdpAssociation, UpstreamError, direct, for_proxy};

/// Sends `message` to `target` and checks that it comes back from the target.
async fn round_trip(association: &UdpAssociation, target: &Destination, echo: Destination) {
    let message = format!("datagram to {target:?}");
    let mut scratch = Vec::new();
    association
        .send(target, message.as_bytes(), &mut scratch)
        .await
        .expect("send");
    let mut buffer = vec![0u8; 2048];
    let (from, payload) =
        tokio::time::timeout(Duration::from_secs(5), association.recv(&mut buffer))
            .await
            .expect("an answer in time")
            .expect("receive");
    assert_eq!(&buffer[payload], message.as_bytes());
    assert_eq!(from, echo);
}

#[tokio::test]
async fn socks5_relays_udp_both_ways() {
    let echo = udp_echo().await;
    let login = Some(("user", "secret"));
    let proxy = socks5_proxy(options(login, true)).await;
    let names = table();
    let upstream = for_proxy(
        &address(ProxyProtocol::Socks5, &proxy, login),
        &settings(names.clone()),
    )
    .expect("connector");
    assert!(upstream.carries_udp());
    let association = upstream.associate().await.expect("association");
    assert!(association.relay().is_some());
    round_trip(&association, &by_ip(echo.address), by_ip(echo.address)).await;
    round_trip(&association, &by_name(echo.address), by_ip(echo.address)).await;
    let named = format!("udp {ECHO}:{}", echo.address.port());
    assert!(proxy.seen.all().contains(&named), "{:?}", proxy.seen.all());
    assert!(
        !names.asked().iter().any(|n| n == ECHO),
        "the name was resolved locally"
    );
}

#[tokio::test]
async fn direct_udp_reaches_targets_by_address_and_by_name() {
    let echo = udp_echo().await;
    let upstream = direct(&settings(table()));
    let association = upstream.associate().await.expect("association");
    assert!(association.relay().is_none());
    round_trip(&association, &by_ip(echo.address), by_ip(echo.address)).await;
    round_trip(&association, &by_name(echo.address), by_ip(echo.address)).await;
}

#[tokio::test]
async fn a_port_that_refuses_a_datagram_leaves_the_others_reachable() {
    let echo = udp_echo().await;
    // With a port of ::1 this fails every time without the repair, with one of 127.0.0.1 it did not. A page of the
    // engine lost its socket to either.
    let closed = std::net::UdpSocket::bind("[::1]:0")
        .and_then(|socket| socket.local_addr())
        .expect("a free port");
    let upstream = direct(&settings(table()));
    let association = upstream.associate().await.expect("association");
    for _ in 0..3 {
        association
            .send(&closed.into(), b"anybody there?", &mut Vec::new())
            .await
            .expect("send");
    }
    round_trip(&association, &by_ip(echo.address), by_ip(echo.address)).await;
}

#[tokio::test]
async fn proxies_without_udp_say_so() {
    let http = http_proxy(options(None, false)).await;
    let socks4 = socks4_proxy(options(None, false)).await;
    for (protocol, server) in [
        (ProxyProtocol::Http, &http),
        (ProxyProtocol::Socks4a, &socks4),
    ] {
        let upstream =
            for_proxy(&address(protocol, server, None), &settings(table())).expect("connector");
        assert!(!upstream.carries_udp());
        let error = upstream.associate().await.expect_err("no UDP");
        assert!(matches!(error, UpstreamError::UdpUnsupported), "{error}");
    }
    let tcp_only = socks5_proxy(options(None, false)).await;
    let upstream = for_proxy(
        &address(ProxyProtocol::Socks5, &tcp_only, None),
        &settings(table()),
    )
    .expect("connector");
    let error = upstream
        .associate()
        .await
        .expect_err("UDP ASSOCIATE refused");
    assert!(matches!(error, UpstreamError::Refused(_)), "{error}");
}
