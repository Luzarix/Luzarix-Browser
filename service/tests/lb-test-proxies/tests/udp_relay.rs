//! The gateway's UDP relay: QUIC from the engine's side through the gateway and a UDP-capable proxy (or directly);
//! an association the proxy ends is followed by the next one, and without a next one the engine's ends too; an
//! upstream without UDP refuses the association and the refusal is counted; the probe tells working, refused and
//! silent relays apart, asks again when a datagram is lost, and tells datagrams that leave from another address.

mod common;

use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use common::{address, by_ip, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Listener, Token, Way};
use lb_socks::Destination;
use lb_test_proxies::FAR;
use lb_test_proxies::echo::{stun, udp_echo};
use lb_test_proxies::http::http_proxy;
use lb_test_proxies::socks5::socks5_proxy;
use lb_udp_relay::{UdpSupport, has_udp};
use lb_upstream::proxy_url::ProxyAddress;
use lb_upstream::{UdpAssociation, Upstream, UpstreamError, for_proxy};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

async fn gateway(way: Way) -> (Gateway, Listener, Token) {
    let gateway = Gateway::new(Limits::default());
    let token = gateway.routes().add("profile", way);
    let listener = gateway.listen().await.expect("listener");
    (gateway, listener, token)
}

fn engine(listener: &Listener, token: &Token) -> Arc<dyn Upstream> {
    let address = ProxyAddress {
        protocol: ProxyProtocol::Socks5,
        host: "127.0.0.1".into(),
        port: listener.address().port(),
        username: Some(token.as_str().to_string()),
        password: Some(String::new()),
    };
    for_proxy(&address, &settings(table())).expect("engine side")
}

#[cfg(windows)]
#[tokio::test]
async fn quic_goes_through_the_gateway_and_a_udp_proxy() {
    use lb_test_proxies::quic::{quic_echo_server, quic_round_trip};
    use lb_upstream::direct;
    let (server, _endpoint) = quic_echo_server();
    let proxy = socks5_proxy(options(Some(("user", "secret")), true)).await;
    let upstream = for_proxy(
        &address(ProxyProtocol::Socks5, &proxy, Some(("user", "secret"))),
        &settings(table()),
    )
    .expect("proxy");
    let far = SocketAddr::new(FAR.into(), server.port());
    for (way, server) in [
        (Way::Upstream(upstream), far),
        (Way::Upstream(direct(&settings(table()))), server),
    ] {
        let (gateway, listener, token) = gateway(way).await;
        let association = engine(&listener, &token)
            .associate()
            .await
            .expect("association");
        let message = b"hello over QUIC through the gateway".repeat(100);
        let back = tokio::time::timeout(
            Duration::from_secs(20),
            quic_round_trip(association, server, &message),
        )
        .await
        .expect("in time");
        assert_eq!(back, message);
        let counted = gateway
            .routes()
            .get(token.as_str())
            .expect("route")
            .traffic
            .snapshot();
        assert!(counted.sent > message.len() as u64 && counted.received > message.len() as u64);
    }
    let udp = format!("udp {far}");
    assert!(proxy.seen.all().contains(&udp), "{:?}", proxy.seen.all());
}

#[tokio::test]
async fn an_upstream_without_udp_refuses_and_is_counted() {
    let http = http_proxy(options(None, false)).await;
    let tcp_only = socks5_proxy(options(None, false)).await;
    let ways = [
        Way::Upstream(
            for_proxy(
                &address(ProxyProtocol::Http, &http, None),
                &settings(table()),
            )
            .expect("http"),
        ),
        Way::Upstream(
            for_proxy(
                &address(ProxyProtocol::Socks5, &tcp_only, None),
                &settings(table()),
            )
            .expect("socks5"),
        ),
        Way::Blocked("proxy down".into()),
    ];
    for way in ways {
        let (gateway, listener, token) = gateway(way).await;
        let error = engine(&listener, &token)
            .associate()
            .await
            .expect_err("refused");
        assert!(matches!(error, UpstreamError::Refused(_)), "{error}");
        let counted = gateway
            .routes()
            .get(token.as_str())
            .expect("route")
            .traffic
            .snapshot();
        assert_eq!(counted.udp_refused, 1);
    }
}

/// The probe through a proxy with these options, asking `server`, of a route whose connections leave from 192.0.2.10.
async fn probed(protocol: ProxyProtocol, udp: bool, server: SocketAddr) -> UdpSupport {
    let proxy = match protocol {
        ProxyProtocol::Http => http_proxy(options(None, udp)).await,
        _ => socks5_proxy(options(None, udp)).await,
    };
    let upstream = for_proxy(&address(protocol, &proxy, None), &settings(table())).expect("way");
    let exits = ["192.0.2.10".parse().expect("address")];
    let limit = Duration::from_millis(1200);
    has_udp(upstream.as_ref(), &[by_ip(server)], &exits, limit).await
}

#[tokio::test]
async fn the_probe_tells_working_refused_and_silent_relays_apart() {
    let home = stun(Ipv4Addr::new(192, 0, 2, 10), 0).await;
    let nobody = std::net::UdpSocket::bind("127.0.0.1:0").expect("bind");
    let silent = nobody.local_addr().expect("address");
    let socks5 = ProxyProtocol::Socks5;
    assert_eq!(probed(socks5, true, home.address).await, UdpSupport::Works);
    assert_eq!(probed(socks5, true, silent).await, UdpSupport::Silent);
    for protocol in [socks5, ProxyProtocol::Http] {
        let found = probed(protocol, false, home.address).await;
        assert!(
            matches!(found, UdpSupport::Unsupported(_)),
            "{protocol:?}: {found:?}"
        );
    }
}

#[tokio::test]
async fn one_lost_datagram_does_not_make_a_proxy_one_without_udp() {
    let home = stun(Ipv4Addr::new(192, 0, 2, 10), 1).await;
    let found = probed(ProxyProtocol::Socks5, true, home.address).await;
    assert_eq!(found, UdpSupport::Works);
    assert_eq!(home.seen.all().len(), 2);
}

#[tokio::test]
async fn an_association_that_stays_silent_is_followed_by_a_second_one() {
    // Within the time of one association two requests are sent.
    let home = stun(Ipv4Addr::new(192, 0, 2, 10), 2).await;
    let found = probed(ProxyProtocol::Socks5, true, home.address).await;
    assert_eq!(found, UdpSupport::Works);
    let asked_from = home.seen.all();
    assert_eq!(asked_from[0], asked_from[1]);
    assert_ne!(asked_from[1], asked_from[2], "{asked_from:?}");
}

#[tokio::test]
async fn datagrams_that_leave_from_another_address_are_told() {
    let other = Ipv4Addr::new(192, 0, 2, 99);
    let elsewhere = stun(other, 0).await;
    let found = probed(ProxyProtocol::Socks5, true, elsewhere.address).await;
    assert_eq!(found, UdpSupport::Elsewhere(other.into()));
}

/// Sends `message` until its echo comes back: a datagram may be lost, as anywhere.
async fn heard(association: &UdpAssociation, target: &Destination, message: &[u8]) -> bool {
    let mut buffer = vec![0u8; 2048];
    for _ in 0..20 {
        let sent = association.send(target, message, &mut Vec::new()).await;
        sent.expect("the engine's relay takes datagrams");
        let answer = association.recv(&mut buffer);
        if let Ok(Ok((_, payload))) = tokio::time::timeout(Duration::from_millis(250), answer).await
        {
            assert_eq!(&buffer[payload], message);
            return true;
        }
    }
    false
}

#[tokio::test]
async fn an_association_the_proxy_ends_is_followed_by_the_next() {
    let echo = udp_echo().await;
    let far = Destination::from(SocketAddr::new(FAR.into(), echo.address.port()));
    let mut behaviour = options(None, true);
    behaviour.short_udp = Arc::new(AtomicUsize::new(2));
    let short = behaviour.short_udp.clone();
    let proxy = socks5_proxy(behaviour).await;
    let settings = settings(table());
    let upstream = for_proxy(&address(ProxyProtocol::Socks5, &proxy, None), &settings);
    let (_gateway, listener, token) = gateway(Way::Upstream(upstream.expect("proxy"))).await;
    let association = engine(&listener, &token).associate().await.expect("one");
    for message in [b"first", b"again", b"third"] {
        assert!(heard(&association, &far, message).await, "{message:?}");
    }
    assert_eq!(short.load(Ordering::Relaxed), 0);
    // The proxy is gone: nothing can follow, and the engine is told so.
    short.store(1, Ordering::Relaxed);
    drop(proxy);
    assert!(heard(&association, &far, b"the last").await);
    let told = tokio::time::timeout(Duration::from_secs(5), association.closed()).await;
    assert!(told.is_ok(), "the engine's association stays open");
}
