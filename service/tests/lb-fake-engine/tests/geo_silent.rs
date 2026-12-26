//! A new profile behind a proxy that says nothing does not run: its clock and languages would be the fallbacks, which
//! belong to another place than its address. Values the user has set need no exit.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use lb_api::common::delivery::FilePath;
use lb_service::Service;
use lb_test_proxies::ProxyOptions;
use lb_test_proxies::ip_echo::ip_echo;
use lb_test_proxies::silent::silent_server;
use lb_test_proxies::socks5::socks5_proxy;
use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

const LIMIT: Duration = Duration::from_secs(60);

/// The keys of the warnings and the states of the profile among `events`, in order.
fn told(events: &[Value]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|event| {
            let params = &event["params"];
            params["message_key"].as_str().or(params["status"].as_str())
        })
        .collect()
}

struct Bench {
    service: Arc<Service>,
    calls: Client,
    events: Client,
    request: u64,
}

impl Bench {
    async fn call(&mut self, method: &str, params: Value) -> Value {
        self.request += 1;
        let answer = self.calls.call(self.request, method, params).await;
        assert!(answer.get("error").is_none(), "{method}: {answer}");
        answer["result"].clone()
    }

    /// A profile behind the proxy at `port`; `locale` as the user set it.
    async fn profile(&mut self, name: &str, port: u16, locale: Value) -> String {
        let url = format!("socks5://127.0.0.1:{port}");
        let proxy = self.call("proxies.add", json!({"url": url})).await;
        let network = json!({"proxy": proxy["id"]});
        let params = json!({"meta": {"name": name}, "network": network, "locale": locale});
        self.call("profiles.create", params).await;
        let id = self.service.profiles.resolve(name).expect("id");
        id.0.to_string()
    }

    async fn start(&mut self, id: &str) {
        self.call("profiles.start", json!({"profile": id})).await;
    }
}

async fn bench() -> Bench {
    let (service, server) = service("geo-silent");
    // SAFETY of the test process: the only test of this binary; no host runs yet.
    unsafe { std::env::remove_var(lb_service::runtime::geo::OFFLINE) };
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/io/lb-geo/tests/fixtures/city-test.mmdb");
    let mut settings = service.settings();
    settings.geoip_database = Some(FilePath(fixture.to_string_lossy().into_owned()));
    service.set_settings(settings).expect("settings");
    let events = client(&server, &["profile.state", "profile.warning"]).await;
    let calls = client(&server, &[]).await;
    Bench {
        service,
        calls,
        events,
        request: 0,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_waits_for_its_proxy_and_does_not_run_without_it() {
    let mut bench = bench().await;
    let echo = ip_echo("198.51.100.5").await;
    let mut settings = bench.service.settings();
    settings.ip_check_services = vec![format!("http://127.0.0.1:{}/", echo.address.port())];
    bench.service.set_settings(settings).expect("settings");

    // The proxy loses its exit for good: stopped with the reason, and not started again and again.
    let refusals = Arc::new(AtomicUsize::new(usize::MAX));
    let dead = ProxyOptions {
        refusals: refusals.clone(),
        ..ProxyOptions::default()
    };
    let dead = socks5_proxy(dead).await;
    let id = bench.profile("Dead", dead.address.port(), json!({})).await;
    bench.start(&id).await;
    let seen = wait_states(&mut bench.events, "stopped", 1, LIMIT).await;
    assert_eq!(told(&seen), ["starting", "network.no_exit", "stopped"]);
    let last = seen.last().expect("state");
    assert!(last["params"]["error"].is_string(), "{last}");

    // It has an exit again after the first try: the run begins with the values of the exit.
    refusals.store(1, Ordering::Relaxed);
    bench.start(&id).await;
    let seen = wait_states(&mut bench.events, "running", 1, LIMIT).await;
    assert_eq!(told(&seen), ["starting", "running"]);
    let profile = bench.service.profiles.resolve("Dead").expect("id");
    let (_, state) = bench.service.profiles.get(&profile).expect("state");
    let zone = state.resolved.timezone.expect("zone");
    assert_eq!(zone.0, "America/Los_Angeles");
    bench.call("profiles.stop", json!({"profile": id})).await;
    wait_states(&mut bench.events, "stopped", 1, LIMIT).await;

    // The user has set the clock and the languages: nothing depends on the exit.
    refusals.store(usize::MAX, Ordering::Relaxed);
    let locale = json!({"languages": ["de-DE", "de"], "timezone": "Europe/Berlin"});
    let own = bench.profile("Own", dead.address.port(), locale).await;
    bench.start(&own).await;
    let seen = wait_states(&mut bench.events, "running", 1, LIMIT).await;
    assert_eq!(
        told(&seen),
        ["starting", "network.geo_unresolved", "running"]
    );
    bench.call("profiles.stop", json!({"profile": own})).await;
    wait_states(&mut bench.events, "stopped", 1, LIMIT).await;

    // A proxy that accepts and says nothing: a stop does not wait for the tries.
    let mute = silent_server().await;
    let id = bench.profile("Mute", mute.address.port(), json!({})).await;
    bench.start(&id).await;
    wait_states(&mut bench.events, "starting", 1, LIMIT).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let asked = Instant::now();
    bench.call("profiles.stop", json!({"profile": id})).await;
    assert!(
        asked.elapsed() < Duration::from_secs(4),
        "{:?}",
        asked.elapsed()
    );
}
