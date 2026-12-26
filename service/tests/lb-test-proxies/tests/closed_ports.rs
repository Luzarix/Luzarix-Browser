//! A closed port of a site behind a proxy: the proxy says so at once, the engine hears it as late as from Windows.

mod common;

use std::time::{Duration, Instant};

use common::{address, by_ip, by_name, echo_through, engine, gateway, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_test_proxies::socks5::socks5_proxy;
use lb_upstream::{UpstreamError, for_proxy};

#[tokio::test]
async fn a_closed_port_is_refused_as_late_as_in_windows() {
    let closed = std::net::TcpListener::bind("127.0.0.1:0")
        .expect("bind")
        .local_addr()
        .expect("address");
    let proxy = socks5_proxy(options(None, false)).await;
    let way = for_proxy(
        &address(ProxyProtocol::Socks5, &proxy, None),
        &settings(table()),
    );
    let (_gateway, listener, token) = gateway(way.expect("proxy")).await;
    let client = engine(&listener, &token);
    let long = Duration::from_millis(1_900);
    // The site's port, then one of this computer, which no proxy is asked for: refused at once.
    for (target, late) in [(by_name(closed), true), (by_ip(closed), false)] {
        let begun = Instant::now();
        let error = echo_through(client.as_ref(), &target)
            .await
            .expect_err("nobody listens");
        assert!(matches!(error, UpstreamError::Refused(_)), "{error}");
        assert_eq!(begun.elapsed() > long, late, "{:?}", begun.elapsed());
    }
}
