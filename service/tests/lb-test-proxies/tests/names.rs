//! The name policy: through a proxy no resolver is asked for a target's name (SOCKS4, which carries no names, asks
//! the DNS-over-HTTPS resolver); in direct mode names go to the DoH server and are cached; the system resolver is
//! never asked for a target. (The DoH test server serves TLS with rustls, so these tests run on Windows.)

#![cfg(windows)]

mod common;

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use common::{ECHO, address, by_name, echo_through, options, protocols, server, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_api::methods::service::settings::DohServer;
use lb_test_proxies::TestServer;
use lb_test_proxies::doh::doh_server;
use lb_test_proxies::echo::tcp_echo;
use lb_test_proxies::identity::root_pem;
use lb_upstream::doh::DohNames;
use lb_upstream::{FixedNames, Settings, SystemNames, Timeouts, UpstreamError, direct, for_proxy};

async fn doh() -> (TestServer, Arc<DohNames>) {
    let local = vec![IpAddr::V4(Ipv4Addr::LOCALHOST)];
    let server = doh_server(BTreeMap::from([(ECHO.to_string(), local)])).await;
    let config = DohServer {
        url: format!("https://localhost:{}/dns-query", server.address.port()),
        addresses: vec![IpAddr::V4(Ipv4Addr::LOCALHOST)],
    };
    let names = DohNames::new(&config, &[root_pem()], Duration::from_secs(5)).expect("resolver");
    (server, Arc::new(names))
}

fn settings(servers: Arc<FixedNames>, targets: Arc<DohNames>) -> Settings {
    Settings {
        servers,
        targets,
        timeouts: Timeouts::default(),
        extra_roots: vec![root_pem()],
        ready: 0,
    }
}

#[tokio::test]
async fn direct_mode_asks_the_doh_server_once_per_name() {
    let echo = tcp_echo().await;
    let (resolver, targets) = doh().await;
    let servers = Arc::new(FixedNames::default());
    let upstream = direct(&settings(servers.clone(), targets));
    for _ in 0..3 {
        echo_through(upstream.as_ref(), &by_name(echo.address))
            .await
            .expect("by name");
    }
    let mut asked = resolver.seen.all();
    asked.sort();
    assert_eq!(
        asked,
        vec![format!("{ECHO} A"), format!("{ECHO} AAAA")],
        "one lookup, then the cache"
    );
    let unknown = lb_socks::Destination {
        address: lb_socks::Address::Domain("unknown.test".into()),
        port: 1,
    };
    let error = echo_through(upstream.as_ref(), &unknown)
        .await
        .expect_err("no such name");
    assert!(matches!(error, UpstreamError::Resolve(_)), "{error}");
    assert!(servers.asked().is_empty());
    assert_eq!(SystemNames::lookups(), 0);
}

#[tokio::test]
async fn proxy_mode_asks_no_resolver_for_target_names() {
    let echo = tcp_echo().await;
    for protocol in protocols() {
        let (resolver, targets) = doh().await;
        let proxy = server(protocol, options(None, false)).await;
        let servers = table();
        let upstream = for_proxy(
            &address(protocol, &proxy, None),
            &settings(servers.clone(), targets),
        )
        .expect("proxy");
        echo_through(upstream.as_ref(), &by_name(echo.address))
            .await
            .unwrap_or_else(|e| panic!("{protocol:?}: {e}"));
        let asked = resolver.seen.all();
        if protocol == ProxyProtocol::Socks4 {
            assert!(
                asked.contains(&format!("{ECHO} A")),
                "SOCKS4 resolves over DoH: {asked:?}"
            );
        } else {
            assert!(
                asked.is_empty(),
                "{protocol:?} asked the resolver: {asked:?}"
            );
        }
        assert!(
            servers.asked().iter().all(|n| n == "localhost"),
            "{:?}",
            servers.asked()
        );
    }
    assert_eq!(SystemNames::lookups(), 0);
}
