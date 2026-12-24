//! Names behind a proxy: a query to a route's DNS endpoint, over UDP or TCP, is answered by the resolver at the proxy's
//! far side, reached by a tunnel of the proxy, whether the proxy carries datagrams or not. (The resolver of the tests
//! serves TLS with rustls, so these tests run on Windows.)

#![cfg(windows)]

mod common;

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use common::{address, options, server, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Resolver, Way};
use lb_socks::{Address, Destination};
use lb_test_proxies::doh::doh_server;
use lb_test_proxies::identity::root_pem;
use lb_upstream::for_proxy;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};

const PATIENCE: Duration = Duration::from_secs(5);
const SHOP: Ipv4Addr = Ipv4Addr::new(203, 0, 113, 7);
/// A query for the IPv4 address of `shop.test` with an EDNS record, as Chrome sends it.
const QUERY: &[u8] =
    b"\x12\x34\x01\x00\x00\x01\x00\x00\x00\x00\x00\x01\x04shop\x04test\x00\x00\x01\x00\x01\
    \x00\x00\x29\x04\xd0\x00\x00\x00\x00\x00\x00";

async fn over_udp(endpoint: SocketAddr) -> Vec<u8> {
    let socket = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    socket.send_to(QUERY, endpoint).await.expect("send");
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

/// A route through a proxy of `protocol`; both ways of asking are answered from behind it.
async fn answers_through(protocol: ProxyProtocol, udp: bool) {
    let known = BTreeMap::from([("shop.test".to_string(), vec![IpAddr::V4(SHOP)])]);
    let resolver = doh_server(known).await;
    let proxy = server(protocol, options(None, udp)).await;
    let upstream = for_proxy(&address(protocol, &proxy, None), &settings(table())).expect("proxy");
    assert_eq!(upstream.carries_udp(), protocol == ProxyProtocol::Socks5);

    let gateway = Gateway::with_resolver(
        Limits::default(),
        Resolver {
            address: Destination {
                address: Address::V4(Ipv4Addr::LOCALHOST),
                port: resolver.address.port(),
            },
            name: "localhost".into(),
            extra_roots: vec![root_pem()],
            ..Resolver::default()
        },
    );
    let token = gateway.routes().add("profile", Way::Upstream(upstream));
    let endpoint = gateway
        .dns_endpoint(&token)
        .await
        .expect("ports")
        .expect("route");

    for answer in [
        over_udp(endpoint.address()).await,
        over_tcp(endpoint.address()).await,
    ] {
        assert_eq!(answer[..2], QUERY[..2], "the query's own number");
        assert_eq!(answer[3] & 0x0F, 0, "no error");
        assert!(answer.ends_with(&SHOP.octets()), "{answer:?}");
    }
    assert_eq!(resolver.seen.all(), ["shop.test A", "shop.test A"]);
    let tunnel = resolver.address.to_string();
    assert_eq!(proxy.seen.all(), [tunnel.clone(), tunnel], "tunnels only");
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
