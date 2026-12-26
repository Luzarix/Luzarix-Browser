//! A gateway whose one route leads through a test proxy, for the engine check of names (`engine/build/names_check.py`):
//! an HTTP proxy, or a SOCKS5 proxy that carries UDP. Behind it answers a resolver of its own that knows one name, a
//! site far away which the proxy reaches on this computer. The gateway's address, the route token, its DNS endpoint and
//! the site's address come first as one JSON line; when the input ends, a second line tells what the proxy and the
//! resolver were asked for, whether the route refused a datagram and whether this computer's own resolver was asked for
//! the name (`null`: it keeps no names).
//!
//! ```text
//! cargo run -p lb-test-proxies --example gateway_proxied -- http site.test
//! ```

#[cfg(windows)]
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut arguments = std::env::args().skip(1);
    let (protocol, name) = (arguments.next(), arguments.next());
    match (protocol.as_deref(), name) {
        (Some("http"), Some(name)) => proxied::serve(proxied::ProxyProtocol::Http, name).await,
        (Some("socks5"), Some(name)) => proxied::serve(proxied::ProxyProtocol::Socks5, name).await,
        _ => {
            eprintln!("usage: gateway_proxied http|socks5 <name>");
            std::process::exit(2);
        }
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("the resolver behind the proxy serves TLS on Windows only");
    std::process::exit(2);
}

#[cfg(windows)]
mod proxied {
    use std::collections::BTreeMap;
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::Arc;

    pub(crate) use lb_api::methods::proxies::info::ProxyProtocol;
    use lb_gateway::{Gateway, Limits, Resolver, Way};
    use lb_socks::{Address, Destination};
    use lb_test_proxies::doh::doh_server;
    use lb_test_proxies::http::http_proxy;
    use lb_test_proxies::identity::root_pem;
    use lb_test_proxies::socks5::socks5_proxy;
    use lb_test_proxies::{FAR, ProxyOptions, TestServer};
    use lb_upstream::proxy_url::ProxyAddress;
    use lb_upstream::{FixedNames, Settings, Upstream, for_proxy};
    use serde_json::json;
    use tokio::io::AsyncReadExt;

    /// The proxy and the route through it. The proxy knows no names: the engine asks it for addresses only.
    async fn proxy(protocol: ProxyProtocol) -> (TestServer, Arc<dyn Upstream>) {
        let options = ProxyOptions {
            udp: protocol == ProxyProtocol::Socks5,
            ..ProxyOptions::default()
        };
        let server = match protocol {
            ProxyProtocol::Socks5 => socks5_proxy(options).await,
            _ => http_proxy(options).await,
        };
        let address = ProxyAddress {
            protocol,
            host: server.address.ip().to_string(),
            port: server.address.port(),
            username: None,
            password: None,
        };
        let settings = Settings {
            servers: Arc::new(FixedNames::default()),
            ..Settings::default()
        };
        let upstream = for_proxy(&address, &settings).expect("the route");
        (server, upstream)
    }

    /// The resolver behind the proxy, as the gateway asks it.
    fn behind_the_proxy(server: &TestServer) -> Resolver {
        Resolver {
            addresses: vec![Destination {
                address: Address::V4(Ipv4Addr::LOCALHOST),
                port: server.address.port(),
            }],
            name: "localhost".into(),
            extra_roots: vec![root_pem()],
            ..Resolver::default()
        }
    }

    /// Serves until the input ends.
    pub(crate) async fn serve(protocol: ProxyProtocol, name: String) {
        let site = vec![IpAddr::V4(FAR)];
        let resolver = doh_server(BTreeMap::from([(name.clone(), site)])).await;
        let (proxy, upstream) = proxy(protocol).await;
        let gateway = Gateway::with_resolver(Limits::default(), behind_the_proxy(&resolver));
        let token = gateway.routes().add("check", Way::Upstream(upstream));
        let listener = gateway.listen().await.expect("listen on 127.0.0.1");
        let dns = gateway
            .dns_endpoint(&token)
            .await
            .expect("DNS endpoint")
            .expect("the route");
        println!(
            "{}",
            json!({"address": listener.address(), "token": token.as_str(), "dns": dns.address(),
                   "resolver": resolver.address, "site": FAR})
        );
        let _ = tokio::io::stdin().read_to_end(&mut Vec::new()).await;
        let route = gateway.routes().get(token.as_str()).expect("the route");
        println!(
            "{}",
            json!({"proxy": proxy.seen.all(), "resolver": resolver.seen.all(),
                   "udp_refused": route.traffic.snapshot().udp_refused,
                   "system_resolver": lb_platform::dns_cache::holds(&name).ok()})
        );
    }
}
