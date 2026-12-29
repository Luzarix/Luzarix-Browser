//! A standalone gateway whose one route leads through the real Tor network, for the engine checks behind it: like
//! `gateway_direct` of `lb-gateway` it prints its address, the route token and its DNS endpoint as one JSON line (once
//! Tor is connected), serves for the given seconds and prints the route's traffic. The files of Tor stay in the second
//! argument's folder, or in one of the temporary folder. The checks' own pages on 127.0.0.1 open past Tor, which leads
//! to no such address; a profile through Tor never reaches them.
//!
//! ```text
//! cargo run -p lb-test-proxies --example gateway_tor -- 60
//! LB_GATEWAY_DIRECT=<gateway_tor.exe> python engine/build/leak_check.py --without-udp --out <folder>
//! ```

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use lb_gateway::{Gateway, Limits, Way};
use lb_socks::Destination;
use lb_tor::arti::ArtiNetwork;
use lb_tor::{Place, Tor, TorWay};
use lb_upstream::{Associating, Connecting, Upstream};
use serde_json::json;

/// Tor for everything but the pages the checks serve on this computer.
#[derive(Debug)]
struct WithOwnPages {
    tor: TorWay,
    pages: Arc<dyn Upstream>,
}

impl Upstream for WithOwnPages {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        if target.address.is_this_computer() {
            return self.pages.connect(target);
        }
        self.tor.connect(target)
    }

    fn associate(&self) -> Associating<'_> {
        self.tor.associate()
    }

    fn carries_udp(&self) -> bool {
        self.tor.carries_udp()
    }

    fn carries_ipv6(&self) -> bool {
        self.tor.carries_ipv6()
    }

    fn reaches_this_computer(&self) -> bool {
        true
    }
}

#[tokio::main]
async fn main() {
    lb_platform::precedence::go_before_ordinary_programs().expect("the place of the service");
    let mut arguments = std::env::args().skip(1);
    let seconds = arguments.next().and_then(|s| s.parse().ok()).unwrap_or(60);
    let folder = arguments.next().map(PathBuf::from);
    let folder = folder.unwrap_or_else(|| std::env::temp_dir().join("lb-gateway-tor"));
    let tor = Tor::of(Arc::new(ArtiNetwork::at(folder)), lb_tor::Limits::default());
    let tor = tor.way(Place::Anywhere);
    tor.opened().await.expect("connected to Tor");
    let names = lb_upstream::Settings {
        targets: Arc::new(lb_upstream::SystemNames),
        ..lb_upstream::Settings::default()
    };
    let pages = lb_upstream::direct(&names);
    let way = Arc::new(WithOwnPages { tor, pages });

    let gateway = Gateway::new(Limits::default());
    let token = gateway.routes().add("check", Way::Upstream(way));
    let listener = gateway.listen().await.expect("listen on 127.0.0.1");
    let dns = gateway.dns_endpoint(&token).await;
    let dns = dns.expect("DNS endpoint").expect("the route");
    println!(
        "{}",
        json!({"address": listener.address(), "token": token.as_str(), "dns": dns.address()})
    );
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    let route = gateway.routes().get(token.as_str()).expect("the route");
    let traffic = route.traffic.snapshot();
    println!(
        "{}",
        json!({"sent": traffic.sent, "received": traffic.received, "opened": traffic.opened,
               "refused": traffic.refused, "udp_refused": traffic.udp_refused})
    );
}
