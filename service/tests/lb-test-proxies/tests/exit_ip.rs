//! The exit IP through every proxy type: several services asked through the route itself, the address most of
//! them report wins (per family); silent services change nothing; no answer at all is an error.

mod common;

use std::net::IpAddr;
use std::time::Duration;

use common::{ECHO, address, options, protocols, server, settings, table};
use lb_geo::{GeoError, exit_ips};
use lb_test_proxies::TestServer;
use lb_test_proxies::ip_echo::ip_echo;
use lb_upstream::{direct, for_proxy};

fn url(service: &TestServer) -> String {
    format!("http://{ECHO}:{}/", service.address.port())
}

fn ip(text: &str) -> IpAddr {
    text.parse().expect("address")
}

/// Services answering: two the same IPv4, one another IPv4, one IPv6, one silent (and on Windows one over HTTPS
/// with the majority's IPv4); returns their URLs and the servers to keep running.
async fn services() -> (Vec<String>, Vec<TestServer>) {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut servers = vec![
        ip_echo("192.0.2.1").await,
        ip_echo("198.51.100.7").await,
        ip_echo("198.51.100.7").await,
        ip_echo("2001:db8::7").await,
    ];
    let mut urls: Vec<String> = servers.iter().map(url).collect();
    let silent = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    urls.push(format!(
        "http://{ECHO}:{}/",
        silent.local_addr().expect("address").port()
    ));
    #[cfg(windows)]
    {
        let secure = lb_test_proxies::ip_echo::https_ip_echo("198.51.100.7").await;
        urls.push(format!("https://localhost:{}/", secure.address.port()));
        servers.push(secure);
    }
    (urls, servers)
}

#[tokio::test]
async fn the_majority_wins_through_every_proxy_type() {
    let (services, servers) = services().await;
    for protocol in protocols() {
        let proxy = server(protocol, options(None, false)).await;
        let upstream =
            for_proxy(&address(protocol, &proxy, None), &settings(table())).expect("proxy");
        let found = exit_ips(
            upstream,
            &services,
            &settings(table()).extra_roots,
            Duration::from_secs(5),
        )
        .await
        .unwrap_or_else(|e| panic!("{protocol:?}: {e}"));
        assert_eq!(
            found.ips,
            vec![ip("198.51.100.7"), ip("2001:db8::7")],
            "{protocol:?}"
        );
        assert_eq!(
            (found.answered, found.asked),
            (services.len() - 1, services.len())
        );
    }
    assert!(
        servers[1].seen.all().len() >= protocols().len(),
        "asked through each proxy"
    );
}

#[tokio::test]
async fn no_answer_is_an_error() {
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        format!(
            "http://127.0.0.1:{}/",
            listener.local_addr().expect("address").port()
        )
    };
    let garbage = ip_echo("not an address").await;
    let services = vec![closed, url(&garbage)];
    let found = exit_ips(
        direct(&settings(table())),
        &services,
        &[],
        Duration::from_secs(5),
    )
    .await;
    assert!(matches!(found, Err(GeoError::NoExit(_))), "{found:?}");
}
