//! Names behind a proxy: a query to a route's DNS endpoint, over UDP or TCP, is answered by the resolver at the proxy's
//! far side, reached by one tunnel of the proxy, whether the proxy carries datagrams or not and also when it refuses at
//! first. (The resolver of the tests
//! serves TLS with rustls, so these tests run on Windows.)

#![cfg(windows)]

mod common;

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use common::{address, options, server, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{DnsEndpoint, Gateway, Limits, Resolver, Token, Way};
use lb_socks::{Address, Destination};
use lb_test_proxies::doh::doh_server;
use lb_test_proxies::identity::root_pem;
use lb_test_proxies::{ProxyOptions, TestServer};
use lb_upstream::{dns_wire, for_proxy};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};

const PATIENCE: Duration = Duration::from_secs(5);
const SHOP: Ipv4Addr = Ipv4Addr::new(203, 0, 113, 7);
/// A query for the IPv4 address of `shop.test` with an EDNS record, which Chrome's DNS client leaves out.
const QUERY: &[u8] =
    b"\x12\x34\x01\x00\x00\x01\x00\x00\x00\x00\x00\x01\x04shop\x04test\x00\x00\x01\x00\x01\
    \x00\x00\x29\x04\xd0\x00\x00\x00\x00\x00\x00";

/// A resolver that knows `shop.test`, a proxy before it and a gateway whose one route leads there.
struct Behind {
    resolver: TestServer,
    proxy: TestServer,
    gateway: Gateway,
    token: Token,
}

impl Behind {
    async fn a(protocol: ProxyProtocol, options: ProxyOptions) -> Behind {
        let known = BTreeMap::from([("shop.test".to_string(), vec![IpAddr::V4(SHOP)])]);
        let resolver = doh_server(known).await;
        let gateway = Gateway::with_resolver(
            Limits::default(),
            Resolver {
                addresses: vec![Destination {
                    address: Address::V4(Ipv4Addr::LOCALHOST),
                    port: resolver.address.port(),
                }],
                name: "localhost".into(),
                extra_roots: vec![root_pem()],
                ..Resolver::default()
            },
        );
        let proxy = server(protocol, options).await;
        let token = gateway.routes().add("profile", way(protocol, &proxy));
        Behind {
            resolver,
            proxy,
            gateway,
            token,
        }
    }

    async fn endpoint(&self) -> DnsEndpoint {
        let endpoint = self.gateway.dns_endpoint(&self.token).await;
        endpoint.expect("ports").expect("route")
    }

    /// The tunnel every question travels in.
    fn tunnel(&self) -> String {
        self.resolver.address.to_string()
    }
}

fn way(protocol: ProxyProtocol, proxy: &TestServer) -> Way {
    let settings = settings(table());
    Way::Upstream(for_proxy(&address(protocol, proxy, None), &settings).expect("proxy"))
}

async fn over_udp(endpoint: SocketAddr, query: &[u8]) -> Vec<u8> {
    let socket = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    socket.send_to(query, endpoint).await.expect("send");
    let mut answer = vec![0u8; 1232];
    let received = tokio::time::timeout(PATIENCE, socket.recv_from(&mut answer)).await;
    let (size, _) = received.expect("in time").expect("an answer");
    answer.truncate(size);
    answer
}

async fn over_tcp(endpoint: SocketAddr) -> Vec<u8> {
    let mut stream = TcpStream::connect(endpoint).await.expect("connect");
    let mut framed = (QUERY.len() as u16).to_be_bytes().to_vec();
    framed.extend_from_slice(QUERY);
    stream.write_all(&framed).await.expect("write");
    let read = async {
        let size = stream.read_u16().await?;
        let mut answer = vec![0u8; usize::from(size)];
        stream.read_exact(&mut answer).await.map(|_| answer)
    };
    let received = tokio::time::timeout(PATIENCE, read).await;
    received.expect("in time").expect("an answer")
}

fn is_the_shop(answer: &[u8]) {
    assert_eq!(answer[..2], QUERY[..2], "the query's own number");
    assert_eq!(answer[3] & 0x0F, 0, "no error");
    assert!(answer.ends_with(&SHOP.octets()), "{answer:?}");
}

/// A route through a proxy of `protocol`; both ways of asking are answered from behind it, the second from what the
/// first brought.
async fn answers_through(protocol: ProxyProtocol, udp: bool) {
    let behind = Behind::a(protocol, options(None, udp)).await;
    let endpoint = behind.endpoint().await;
    is_the_shop(&over_udp(endpoint.address(), QUERY).await);
    is_the_shop(&over_tcp(endpoint.address()).await);
    assert_eq!(behind.resolver.seen.all(), ["shop.test A"]);
    assert_eq!(behind.proxy.seen.all(), [behind.tunnel()], "a tunnel only");
}

#[tokio::test]
async fn an_http_proxy_leads_to_the_resolver_behind_it() {
    answers_through(ProxyProtocol::Http, false).await;
}

#[tokio::test]
async fn a_socks5_proxy_with_udp_leads_to_the_resolver_behind_it() {
    answers_through(ProxyProtocol::Socks5, true).await;
}

#[tokio::test]
async fn a_socks5_proxy_without_udp_leads_to_the_resolver_behind_it() {
    answers_through(ProxyProtocol::Socks5, false).await;
}

#[tokio::test]
async fn askers_that_do_not_wait_end_nothing_for_the_others() {
    let behind = Behind::a(ProxyProtocol::Socks5, options(None, false)).await;
    let endpoint = behind.endpoint().await;
    for n in 0..5 {
        let query = dns_wire::query(&format!("n{n}.test"), dns_wire::RecordType::A);
        let gone = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
        let query = query.expect("a name");
        gone.send_to(&query, endpoint.address())
            .await
            .expect("send");
    }
    let all_asked = async {
        while behind.resolver.seen.all().len() < 5 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let asked = tokio::time::timeout(PATIENCE, all_asked).await;
    asked.expect("every question went out");
    is_the_shop(&over_udp(endpoint.address(), QUERY).await);
}

#[tokio::test]
async fn many_names_at_once_travel_in_one_tunnel() {
    let behind = Behind::a(ProxyProtocol::Socks5, options(None, false)).await;
    let endpoint = behind.endpoint().await;
    let asked = (0..100).map(|n| {
        let name = format!("n{}.test", n / 2);
        let query = dns_wire::query(&name, dns_wire::RecordType::A).expect("a name");
        let at = endpoint.address();
        tokio::spawn(async move { over_udp(at, &query).await })
    });
    for answer in asked.collect::<Vec<_>>() {
        assert_eq!(answer.await.expect("answered")[3] & 0x0F, 3, "no such name");
    }
    assert_eq!(behind.proxy.seen.all().len(), 1, "tunnels");
}

#[tokio::test]
async fn a_name_without_an_answer_keeps_the_tunnel_for_the_others() {
    let behind = Behind::a(ProxyProtocol::Socks5, options(None, false)).await;
    let endpoint = behind.endpoint().await;
    let silent = dns_wire::query("ad.silent.test", dns_wire::RecordType::A).expect("a name");
    let asker = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    asker
        .send_to(&silent, endpoint.address())
        .await
        .expect("send");
    // Longer than an answer may take: then the silent name is asked again.
    let begun = Instant::now();
    for n in 0.. {
        let name = format!("n{n}.test");
        let query = dns_wire::query(&name, dns_wire::RecordType::A).expect("a name");
        over_udp(endpoint.address(), &query).await;
        if begun.elapsed() > Duration::from_secs(6) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let asked = behind.resolver.seen.all();
    let again = asked.iter().filter(|name| *name == "ad.silent.test A");
    assert_eq!(again.count(), 2, "asked again");
    assert_eq!(behind.proxy.seen.all().len(), 1, "tunnels");
}

#[tokio::test]
async fn a_name_is_asked_again_when_the_proxy_refuses() {
    let options = options(None, false);
    options.refusals.store(2, Ordering::Relaxed);
    let behind = Behind::a(ProxyProtocol::Socks5, options).await;
    is_the_shop(&over_udp(behind.endpoint().await.address(), QUERY).await);
    assert_eq!(behind.proxy.seen.all().len(), 3, "tries");
}

#[tokio::test]
async fn a_connection_that_stalls_gets_another_beside_it() {
    let options = options(None, false);
    options.stalls.store(1, Ordering::Relaxed);
    let behind = Behind::a(ProxyProtocol::Socks5, options).await;
    let begun = Instant::now();
    is_the_shop(&over_udp(behind.endpoint().await.address(), QUERY).await);
    assert!(
        begun.elapsed() < Duration::from_secs(3),
        "{:?}",
        begun.elapsed()
    );
    assert_eq!(behind.proxy.seen.all().len(), 2, "tries");
}

#[tokio::test]
async fn another_way_out_is_asked_anew() {
    let behind = Behind::a(ProxyProtocol::Socks5, options(None, false)).await;
    let endpoint = behind.endpoint().await;
    is_the_shop(&over_udp(endpoint.address(), QUERY).await);
    let other = server(ProxyProtocol::Http, options(None, false)).await;
    let routes = behind.gateway.routes();
    assert!(routes.replace(&behind.token, way(ProxyProtocol::Http, &other)));
    is_the_shop(&over_udp(endpoint.address(), QUERY).await);
    assert_eq!(other.seen.all(), [behind.tunnel()]);
    assert!(routes.replace(&behind.token, Way::Blocked("no proxy".into())));
    let route = routes.get(behind.token.as_str()).expect("route");
    let socket = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    socket
        .send_to(QUERY, endpoint.address())
        .await
        .expect("send");
    let silent = tokio::time::timeout(Duration::from_millis(300), socket.recv(&mut [0; 64])).await;
    assert!(silent.is_err(), "{} answers without a way", route.label);
}
