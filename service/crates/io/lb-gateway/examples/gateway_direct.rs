//! A standalone gateway with one direct route, for engine checks without the service (spike A-05): prints its
//! address, the route token and its DNS endpoint as one JSON line, serves for the given seconds, then prints the route's
//! traffic. Like the service it works on several threads and goes before ordinary programs: a gateway that waits for a
//! processor makes Chrome give names up, and a check would blame the engine.
//!
//! ```text
//! cargo run -p lb-gateway --example gateway_direct -- 60
//! ```

use std::time::Duration;

use lb_gateway::{Gateway, Limits, Way};

#[tokio::main]
async fn main() {
    lb_platform::precedence::go_before_ordinary_programs().expect("the place of the service");
    let seconds: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    let gateway = Gateway::new(Limits::default());
    // Target names resolved by this computer's resolver (the service uses DoH; a check needs no more).
    let settings = lb_upstream::Settings {
        targets: std::sync::Arc::new(lb_upstream::SystemNames),
        ..lb_upstream::Settings::default()
    };
    let upstream = lb_upstream::direct(&settings);
    let token = gateway.routes().add("check", Way::Upstream(upstream));
    let listener = gateway.listen().await.expect("listen on 127.0.0.1");
    let dns = gateway
        .dns_endpoint(&token)
        .await
        .expect("DNS endpoint")
        .expect("the route");
    println!(
        "{{\"address\": \"{}\", \"token\": \"{}\", \"dns\": \"{}\"}}",
        listener.address(),
        token.as_str(),
        dns.address()
    );
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    let traffic = gateway
        .routes()
        .get(token.as_str())
        .expect("the route")
        .traffic
        .snapshot();
    println!(
        "{{\"sent\": {}, \"received\": {}, \"opened\": {}, \"refused\": {}, \"udp_refused\": {}}}",
        traffic.sent, traffic.received, traffic.opened, traffic.refused, traffic.udp_refused
    );
    drop((listener, dns));
}
