//! IPv6 is there as a whole or not at all: behind a way without it the engine's questions for IPv6 addresses are
//! answered here, connections to them are refused at once and datagrams to them go nowhere, and the proxy hears of none.
//! A proxy has IPv6 when connections to IPv6 addresses open through it, whatever it does with datagrams and names.

mod common;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{address, by_ip, echo_through, engine, gateway, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_proxy_check::{Asked, route_exit};
use lb_socks::{Address, Destination};
use lb_test_proxies::echo::udp_echo;
use lb_test_proxies::ip_echo::ip_echo;
use lb_test_proxies::socks5::socks5_proxy;
use lb_test_proxies::{FAR, TestServer};
use lb_upstream::dns_wire::{RecordType, answer, query};
use lb_upstream::{Associating, Connecting, Upstream, UpstreamError, carrying, direct, for_proxy};
use tokio::net::UdpSocket;

const PATIENCE: Duration = Duration::from_secs(5);
const SITE: Ipv6Addr = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0x80);
const FOUR: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 10);

fn site(port: u16) -> Destination {
    Destination {
        address: Address::V6(SITE),
        port,
    }
}

/// `proxy` used without IPv6.
fn without_ipv6(proxy: &TestServer) -> Arc<dyn Upstream> {
    let way = address(ProxyProtocol::Socks5, proxy, None);
    carrying(
        for_proxy(&way, &settings(table())).expect("proxy"),
        true,
        false,
    )
}

#[tokio::test]
async fn a_question_for_ipv6_addresses_never_leaves() {
    let proxy = socks5_proxy(options(None, true)).await;
    let (gateway, _listener, token) = gateway(without_ipv6(&proxy)).await;
    let endpoint = gateway.dns_endpoint(&token).await;
    let endpoint = endpoint.expect("ports").expect("route");
    let socket = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    let asked = query("shop.test", RecordType::Aaaa).expect("a name");
    let sent = socket.send_to(&asked, endpoint.address()).await;
    sent.expect("send");
    let mut got = vec![0u8; 1232];
    let size = tokio::time::timeout(PATIENCE, socket.recv(&mut got)).await;
    let message = &got[..size.expect("in time").expect("an answer")];
    assert_eq!(message[..2], asked[..2], "the question's own number");
    assert_eq!(message[3] & 0x0F, 0, "the name is not unknown");
    let found = answer(message, RecordType::Aaaa).map(|found| found.addresses);
    assert!(found.is_ok_and(|addresses| addresses.is_empty()));
    assert!(proxy.seen.all().is_empty(), "{:?}", proxy.seen.all());
}

#[tokio::test]
async fn a_connection_to_an_ipv6_address_is_refused_at_once() {
    let proxy = socks5_proxy(options(None, true)).await;
    let (_gateway, listener, token) = gateway(without_ipv6(&proxy)).await;
    let begun = Instant::now();
    let refused = echo_through(engine(&listener, &token).as_ref(), &site(443)).await;
    let error = refused.expect_err("refused").to_string();
    assert!(error.contains("NetworkUnreachable"), "{error}");
    assert!(begun.elapsed() < Duration::from_millis(500));
    assert!(proxy.seen.all().is_empty(), "{:?}", proxy.seen.all());
}

#[tokio::test]
async fn a_datagram_to_an_ipv6_address_goes_nowhere_and_the_others_go_on() {
    let echo = udp_echo().await;
    let proxy = socks5_proxy(options(None, true)).await;
    let (_gateway, listener, token) = gateway(without_ipv6(&proxy)).await;
    let association = engine(&listener, &token).associate().await;
    let association = association.expect("association");
    let far = SocketAddr::new(FAR.into(), echo.address.port());
    for target in [site(3478), far.into()] {
        let sent = association.send(&target, b"hello", &mut Vec::new()).await;
        sent.expect("send");
    }
    let mut buffer = vec![0u8; 64];
    let answer = tokio::time::timeout(PATIENCE, association.recv(&mut buffer)).await;
    let (_, payload) = answer.expect("in time").expect("the far answer");
    assert_eq!(&buffer[payload], b"hello");
    assert_eq!(proxy.seen.all().last(), Some(&format!("udp {far}")));
    assert_eq!(proxy.seen.all().len(), 1, "{:?}", proxy.seen.all());
}

/// A proxy with an IPv6 exit: targets with IPv6 addresses are the servers of this test.
#[derive(Debug)]
struct WithIpv6(Arc<dyn Upstream>);

impl Upstream for WithIpv6 {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        Box::pin(async move {
            let here = by_ip(SocketAddr::new(
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                target.port,
            ));
            self.0.connect(&here).await
        })
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }
}

/// The exit of `way` when its services by name tell `by_name` and the one with an IPv6 address the text `told`.
async fn exit(way: Arc<dyn Upstream>, by_name: &[&TestServer], told: &TestServer) -> Vec<IpAddr> {
    let urls = by_name.iter();
    let urls: Vec<String> = urls.map(|s| format!("http://{}/", s.address)).collect();
    let asked = Asked {
        services: &urls,
        ipv6: &format!("http://[{SITE}]:{}/cdn-cgi/trace", told.address.port()),
        extra_roots: &[],
        limit: PATIENCE,
        stun: &[],
        udp_limit: PATIENCE,
    };
    route_exit(&way, asked).await.expect("an exit").0.ips
}

#[tokio::test]
async fn an_exit_has_ipv6_when_connections_to_ipv6_addresses_open() {
    let four = ip_echo(&FOUR.to_string()).await;
    let six = ip_echo("2001:db8::7").await;
    let trace = ip_echo("fl=1\nh=one\nip=2001:db8::7\nts=1.0").await;
    let seven = IpAddr::from([0x2001, 0xdb8, 0, 0, 0, 0, 0, 7]);
    let plain = direct(&settings(table()));
    let whole = Arc::new(WithIpv6(plain.clone()));
    assert_eq!(exit(whole, &[&four], &trace).await, [FOUR.into(), seven]);
    // The proxy names an IPv6 address for names it looks up itself, and opens nothing to one it is given.
    let halved = carrying(plain, true, false);
    assert_eq!(
        exit(halved, &[&four, &six], &trace).await,
        [IpAddr::from(FOUR)]
    );
}
