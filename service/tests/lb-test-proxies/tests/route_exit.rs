//! The exit of a route asked for together with its UDP: a session that moves to another exit with its UDP association is
//! told by the address it stays with; UDP from elsewhere is told when connections do not follow.

mod common;

use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use common::{ECHO, address, by_ip, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_proxy_check::{Asked, route_exit};
use lb_test_proxies::TestServer;
use lb_test_proxies::echo::stun;
use lb_test_proxies::ip_echo::{ip_echo, moving_ip_echo};
use lb_test_proxies::socks5::socks5_proxy;
use lb_udp_relay::UdpSupport;
use lb_upstream::for_proxy;

const OLD: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 10);
const KEPT: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 20);

/// The exit `service` tells through a SOCKS5 proxy whose datagrams leave from [`KEPT`], its UDP, and how often the
/// service was asked.
async fn found(service: &TestServer) -> (Vec<IpAddr>, UdpSupport, usize) {
    let datagrams = stun(KEPT, 0).await;
    let proxy = socks5_proxy(options(None, true)).await;
    let way = address(ProxyProtocol::Socks5, &proxy, None);
    let upstream = for_proxy(&way, &settings(table())).expect("way");
    let asked = Asked {
        services: &[format!("http://{ECHO}:{}/", service.address.port())],
        ipv6: "",
        extra_roots: &[],
        limit: Duration::from_secs(5),
        stun: &[by_ip(datagrams.address)],
        udp_limit: Duration::from_secs(5),
    };
    let (exit, udp) = route_exit(&upstream, asked).await.expect("an exit");
    (exit.ips, udp, service.seen.all().len())
}

#[tokio::test]
async fn a_steady_exit_is_asked_for_once() {
    let service = ip_echo(&KEPT.to_string()).await;
    let told = (vec![KEPT.into()], UdpSupport::Works, 1);
    assert_eq!(found(&service).await, told);
}

#[tokio::test]
async fn an_exit_that_moves_with_the_association_is_the_one_it_moved_to() {
    let service = moving_ip_echo(&OLD.to_string(), &KEPT.to_string()).await;
    let told = (vec![KEPT.into()], UdpSupport::Works, 2);
    assert_eq!(found(&service).await, told);
}

#[tokio::test]
async fn datagrams_from_elsewhere_are_told_when_connections_stay() {
    let service = ip_echo(&OLD.to_string()).await;
    let told = (vec![OLD.into()], UdpSupport::Elsewhere(KEPT.into()), 3);
    assert_eq!(found(&service).await, told);
}
