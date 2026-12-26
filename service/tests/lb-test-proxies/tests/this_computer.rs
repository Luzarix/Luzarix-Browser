//! This computer behind a proxy: no proxy is asked for it, neither for a connection nor for a datagram, because what
//! the proxy finds there is its own computer. The engine hears at once that the connection is refused. A profile without
//! a proxy reaches this computer as before.

mod common;

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use common::{address, by_ip, echo_through, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Listener, Token, Way};
use lb_socks::{Address, Destination};
use lb_test_proxies::FAR;
use lb_test_proxies::echo::{tcp_echo, udp_echo};
use lb_test_proxies::socks5::socks5_proxy;
use lb_upstream::proxy_url::ProxyAddress;
use lb_upstream::{Associating, Connecting, Upstream, UpstreamError, direct, for_proxy};

/// A way out like a proxy that counts what it is asked for and opens nothing.
#[derive(Debug, Default)]
struct Counting(AtomicUsize);

impl Upstream for Counting {
    fn connect<'a>(&'a self, _: &'a Destination) -> Connecting<'a> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Box::pin(async { Err(UpstreamError::Refused("nothing is behind it".into())) })
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }
}

async fn gateway(way: Arc<dyn Upstream>) -> (Gateway, Listener, Token) {
    let gateway = Gateway::new(Limits::default());
    let token = gateway.routes().add("profile", Way::Upstream(way));
    let listener = gateway.listen().await.expect("listener");
    (gateway, listener, token)
}

/// The engine's side: a SOCKS5 client of the gateway.
fn engine(listener: &Listener, token: &Token) -> Arc<dyn Upstream> {
    let gateway = ProxyAddress {
        protocol: ProxyProtocol::Socks5,
        host: "127.0.0.1".into(),
        port: listener.address().port(),
        username: Some(token.as_str().to_string()),
        password: Some(String::new()),
    };
    for_proxy(&gateway, &settings(table())).expect("engine side")
}

fn named(name: &str) -> Address {
    Address::Domain(name.into())
}

fn at(address: Address, port: u16) -> Destination {
    Destination { address, port }
}

/// Every way to write this computer.
fn this_computer() -> Vec<Address> {
    vec![
        Address::V4(Ipv4Addr::LOCALHOST),
        Address::V4(Ipv4Addr::new(127, 8, 9, 1)),
        Address::V4(Ipv4Addr::UNSPECIFIED),
        Address::V6(Ipv6Addr::LOCALHOST),
        Address::V6(Ipv6Addr::UNSPECIFIED),
        Address::V6(Ipv4Addr::LOCALHOST.to_ipv6_mapped()),
        named("localhost"),
        named("App.LocalHost."),
        named("127.0.0.1"),
    ]
}

#[tokio::test]
async fn a_connection_is_refused_at_once_and_the_proxy_never_hears_of_it() {
    let proxy = Arc::new(Counting::default());
    let (gateway, listener, token) = gateway(proxy.clone()).await;
    let client = engine(&listener, &token);
    for address in this_computer() {
        let begun = Instant::now();
        let error = echo_through(client.as_ref(), &at(address.clone(), 80))
            .await
            .expect_err("refused");
        assert!(
            error.to_string().contains("ConnectionRefused"),
            "{address:?}: {error}"
        );
        let waited = begun.elapsed();
        assert!(
            waited < Duration::from_millis(500),
            "{address:?}: {waited:?}"
        );
    }
    assert_eq!(proxy.0.load(Ordering::Relaxed), 0);
    let route = gateway.routes().get(token.as_str()).expect("route");
    assert_eq!(
        route.traffic.snapshot().refused,
        this_computer().len() as u64
    );
}

#[tokio::test]
async fn every_other_address_is_the_proxys() {
    let proxy = Arc::new(Counting::default());
    let (_gateway, listener, token) = gateway(proxy.clone()).await;
    let client = engine(&listener, &token);
    let others = [
        Address::V4(Ipv4Addr::new(192, 168, 0, 1)),
        Address::V4(FAR),
        named("localhost.example"),
        named("mylocalhost"),
    ];
    let count = others.len();
    for address in others {
        let error = echo_through(client.as_ref(), &at(address, 80)).await;
        assert!(error.is_err());
    }
    assert_eq!(proxy.0.load(Ordering::Relaxed), count);
}

#[tokio::test]
async fn a_profile_without_a_proxy_reaches_this_computer() {
    let echo = tcp_echo().await;
    let (_gateway, listener, token) = gateway(direct(&settings(table()))).await;
    let client = engine(&listener, &token);
    for address in [Address::V4(Ipv4Addr::LOCALHOST), named("localhost")] {
        let target = at(address, echo.address.port());
        echo_through(client.as_ref(), &target)
            .await
            .unwrap_or_else(|error| panic!("{target:?}: {error}"));
    }
}

#[tokio::test]
async fn a_datagram_never_reaches_the_proxy() {
    let echo = udp_echo().await;
    let proxy = socks5_proxy(options(None, true)).await;
    let upstream = for_proxy(
        &address(ProxyProtocol::Socks5, &proxy, None),
        &settings(table()),
    )
    .expect("proxy");
    let (_gateway, listener, token) = gateway(upstream).await;
    let association = engine(&listener, &token)
        .associate()
        .await
        .expect("association");
    let mut scratch = Vec::new();
    let far = SocketAddr::new(FAR.into(), echo.address.port());
    for target in [by_ip(echo.address), far.into()] {
        association
            .send(&target, b"hello", &mut scratch)
            .await
            .expect("send");
    }
    let mut buffer = vec![0u8; 64];
    let answer = tokio::time::timeout(Duration::from_secs(5), association.recv(&mut buffer));
    let (_, payload) = answer.await.expect("in time").expect("the far answer");
    assert_eq!(&buffer[payload], b"hello");
    assert_eq!(proxy.seen.all().last(), Some(&format!("udp {far}")));
    assert_eq!(echo.seen.all().len(), 1, "only the far site's datagram");
}
