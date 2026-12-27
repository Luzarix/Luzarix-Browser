//! A name with many addresses: whoever takes 512 bytes over UDP, as Chrome does, is told to ask over TCP and gets them
//! all there. Sent whole, the answer counted as a failure and Chrome left the name to its fallback, which knows no HTTPS
//! records (2026-12-27: 31 names of one page). (The resolver of the tests serves TLS with rustls, so this runs on
//! Windows.)

#![cfg(windows)]

mod common;

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use common::{settings, table};
use lb_gateway::{Gateway, Limits, Resolver, Way};
use lb_socks::{Address, Destination};
use lb_test_proxies::doh::doh_server;
use lb_test_proxies::identity::root_pem;
use lb_upstream::direct;
use lb_upstream::dns_wire::{RecordType, answer, query};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};

const PATIENCE: Duration = Duration::from_secs(5);
const ADDRESSES: u8 = 60;

#[tokio::test]
async fn a_large_answer_is_asked_for_over_tcp() {
    let many = (1..=ADDRESSES).map(|n| IpAddr::V4(Ipv4Addr::new(203, 0, 113, n)));
    let known = BTreeMap::from([("ads.test".to_string(), many.collect())]);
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
    let way = Way::Upstream(direct(&settings(table())));
    let token = gateway.routes().add("profile", way);
    let endpoint = gateway.dns_endpoint(&token).await;
    let endpoint = endpoint.expect("ports").expect("route");
    let asked = query("ads.test", RecordType::A).expect("a name");

    let over_udp = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    let sent = over_udp.send_to(&asked, endpoint.address()).await;
    sent.expect("send");
    let mut got = [0u8; 4096];
    let size = tokio::time::timeout(PATIENCE, over_udp.recv(&mut got)).await;
    let size = size.expect("in time").expect("an answer");
    assert!(size <= 512, "{size} bytes");
    assert_eq!(got[2] & 0x02, 0x02, "ask over TCP");

    let mut over_tcp = TcpStream::connect(endpoint.address())
        .await
        .expect("connect");
    let mut framed = (asked.len() as u16).to_be_bytes().to_vec();
    framed.extend_from_slice(&asked);
    over_tcp.write_all(&framed).await.expect("write");
    let size = tokio::time::timeout(PATIENCE, over_tcp.read_u16()).await;
    let mut whole = vec![0u8; usize::from(size.expect("in time").expect("an answer"))];
    over_tcp.read_exact(&mut whole).await.expect("the rest");
    let found = answer(&whole, RecordType::A).expect("a good answer");
    assert_eq!(found.addresses.len(), usize::from(ADDRESSES));
}
