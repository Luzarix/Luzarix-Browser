//! Names of the home network (`router.local`, `printer`): the engine hears "no such name" as late as on a home
//! computer that has looked for them in its network, and the proxy never hears of them. (Over RESOLVE:
//! `gateway_resolve.rs`.)

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{address, gateway, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_test_proxies::socks5::socks5_proxy;
use lb_upstream::dns_wire::{RecordType, query};
use lb_upstream::{Upstream, for_proxy};
use tokio::net::UdpSocket;

/// What Windows takes, with room for a busy computer.
const TIMELY: std::ops::Range<Duration> =
    Duration::from_millis(2_000)..Duration::from_millis(4_000);
const NO_SUCH_NAME: u8 = 3;

#[tokio::test]
async fn a_name_of_the_home_network_is_looked_for_there() {
    let proxy = socks5_proxy(options(None, true)).await;
    let way = address(ProxyProtocol::Socks5, &proxy, None);
    let way: Arc<dyn Upstream> = for_proxy(&way, &settings(table())).expect("proxy");
    let (gateway, _listener, token) = gateway(way).await;
    let endpoint = gateway.dns_endpoint(&token).await;
    let endpoint = endpoint.expect("ports").expect("route");
    let socket = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    for (name, kind) in [
        ("router.local", RecordType::A),
        ("printer", RecordType::Aaaa),
    ] {
        let asked = query(name, kind).expect("a name");
        let begun = Instant::now();
        let sent = socket.send_to(&asked, endpoint.address()).await;
        sent.expect("send");
        let mut got = [0u8; 1232];
        let size = tokio::time::timeout(TIMELY.end, socket.recv(&mut got)).await;
        let message = &got[..size.expect("in time").expect("an answer")];
        assert!(
            TIMELY.contains(&begun.elapsed()),
            "{name}: {:?}",
            begun.elapsed()
        );
        assert_eq!(message[..2], asked[..2], "the question's own number");
        assert_eq!(message[3] & 0x0F, NO_SUCH_NAME, "{name}");
    }
    assert!(proxy.seen.all().is_empty(), "{:?}", proxy.seen.all());
}
