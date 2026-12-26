//! Shared parts of the upstream tests.

#![allow(dead_code, unreachable_pub)]

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Listener, Token, Way};
use lb_socks::{Address, Destination};
use lb_test_proxies::http::http_proxy;
use lb_test_proxies::socks4::socks4_proxy;
use lb_test_proxies::socks5::socks5_proxy;
use lb_test_proxies::{ProxyOptions, TestServer};
use lb_upstream::proxy_url::ProxyAddress;
use lb_upstream::{FixedNames, Settings, Timeouts, Upstream, UpstreamResult, for_proxy};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// The name of the echo servers in the tables.
pub const ECHO: &str = "echo.test";

/// A table knowing `echo.test` and `localhost`.
pub fn table() -> Arc<FixedNames> {
    let local = vec![IpAddr::V4(Ipv4Addr::LOCALHOST)];
    Arc::new(FixedNames::of([
        (ECHO.to_string(), local.clone()),
        ("localhost".to_string(), local),
    ]))
}

/// Client settings with `names` for proxy servers and targets, short limits and the test root trusted.
pub fn settings(names: Arc<FixedNames>) -> Settings {
    Settings {
        servers: names.clone(),
        targets: names,
        timeouts: Timeouts {
            connect: Duration::from_secs(3),
            handshake: Duration::from_secs(3),
            ..Timeouts::default()
        },
        extra_roots: roots(),
        ready: 0,
    }
}

/// The test servers' root (they serve TLS on Windows).
fn roots() -> Vec<Vec<u8>> {
    #[cfg(windows)]
    return vec![lb_test_proxies::identity::root_pem()];
    #[cfg(not(windows))]
    Vec::new()
}

/// Proxy options with the proxy's own table.
pub fn options(login: Option<(&str, &str)>, udp: bool) -> ProxyOptions {
    ProxyOptions {
        login: login.map(|(u, p)| (u.to_string(), p.to_string())),
        names: table(),
        udp,
        ..ProxyOptions::default()
    }
}

/// The address of `server` as a proxy of `protocol` (host `localhost`).
pub fn address(
    protocol: ProxyProtocol,
    server: &TestServer,
    login: Option<(&str, &str)>,
) -> ProxyAddress {
    ProxyAddress {
        protocol,
        host: "localhost".into(),
        port: server.address.port(),
        username: login.map(|(u, _)| u.to_string()),
        password: login.map(|(_, p)| p.to_string()),
    }
}

/// `echo.test:port`.
pub fn by_name(at: SocketAddr) -> Destination {
    Destination {
        address: Address::Domain(ECHO.into()),
        port: at.port(),
    }
}

/// `127.0.0.1:port`.
pub fn by_ip(at: SocketAddr) -> Destination {
    Destination {
        address: Address::V4(Ipv4Addr::LOCALHOST),
        port: at.port(),
    }
}

/// Opens a stream to a TCP echo `target` and checks that a message comes back.
pub async fn echo_through(upstream: &dyn Upstream, target: &Destination) -> UpstreamResult<()> {
    let mut stream = upstream.connect(target).await?;
    let message = format!("hello through {target:?}");
    stream.write_all(message.as_bytes()).await?;
    let mut back = vec![0u8; message.len()];
    stream.read_exact(&mut back).await?;
    assert_eq!(back, message.as_bytes());
    Ok(())
}

/// A test proxy of `protocol`.
pub async fn server(protocol: ProxyProtocol, options: ProxyOptions) -> TestServer {
    match protocol {
        ProxyProtocol::Http => http_proxy(options).await,
        #[cfg(windows)]
        ProxyProtocol::Https => lb_test_proxies::https::https_proxy(options).await,
        ProxyProtocol::Socks4 | ProxyProtocol::Socks4a => socks4_proxy(options).await,
        ProxyProtocol::Socks5 => socks5_proxy(options).await,
        #[cfg(not(windows))]
        ProxyProtocol::Https => unreachable!("the HTTPS test proxy runs on Windows"),
    }
}

/// Every proxy type with a test server here.
pub fn protocols() -> Vec<ProxyProtocol> {
    let mut all = vec![
        ProxyProtocol::Http,
        ProxyProtocol::Socks4,
        ProxyProtocol::Socks4a,
        ProxyProtocol::Socks5,
    ];
    if cfg!(windows) {
        all.push(ProxyProtocol::Https);
    }
    all
}

/// A gateway whose one route goes `way`, and its listener.
pub async fn gateway(way: Arc<dyn Upstream>) -> (Gateway, Listener, Token) {
    let gateway = Gateway::new(Limits::default());
    let token = gateway.routes().add("profile", Way::Upstream(way));
    let listener = gateway.listen().await.expect("listener");
    (gateway, listener, token)
}

/// The engine's side: a SOCKS5 client of the gateway.
pub fn engine(listener: &Listener, token: &Token) -> Arc<dyn Upstream> {
    let gateway = ProxyAddress {
        protocol: ProxyProtocol::Socks5,
        host: "127.0.0.1".into(),
        port: listener.address().port(),
        username: Some(token.as_str().to_string()),
        password: Some(String::new()),
    };
    for_proxy(&gateway, &settings(table())).expect("engine side")
}
