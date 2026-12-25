//! Geo values: resolved through the profile's route before its first run (exit IP service, GeoIP database), pinned
//! in `state.json`, kept while the route leaves from the same place, and resolved anew behind another proxy or when the
//! proxy's exit has moved to another country.

mod support;

use std::time::Duration;

use lb_api::common::delivery::FilePath;
use lb_profile_schema::ProfileId;
use lb_profile_schema::resolved::Resolved;
use lb_service::Service;
use lb_test_proxies::ProxyOptions;
use lb_test_proxies::TestServer;
use lb_test_proxies::ip_echo::ip_echo;
use lb_test_proxies::socks5::socks5_proxy;
use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

/// The interface locale the host of a profile starts with.
fn interface_locale(service: &Service, id: &ProfileId) -> String {
    let state = std::fs::read(service.layout.host_data(id).join("Local State")).expect("state");
    let state: serde_json::Value = serde_json::from_slice(&state).expect("json");
    state["intl"]["app_locale"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// The computer is one of Germany: its zone, languages, keyboard, fonts, voices and Chrome's own language.
fn assert_german(service: &Service, id: &ProfileId, resolved: &Resolved) {
    assert_eq!(resolved.timezone.as_ref().expect("zone").0, "Europe/Berlin");
    assert_eq!(
        resolved.languages.as_ref().expect("languages").0[0].0,
        "de-DE"
    );
    assert_eq!(resolved.keyboard.as_ref().expect("keyboard").0, "de-DE");
    assert!(resolved.geolocation.is_some());
    let (profile, _) = service.profiles.get(id).expect("profile");
    assert_eq!(profile.device.fonts.set.0, "windows-11/de-DE");
    assert_eq!(profile.device.voices.set.0, "windows-11/de-DE");
    assert_eq!(interface_locale(service, id), "de");
}

/// A profile that is started again and again, and what tells the exit of its route.
struct Bench {
    service: std::sync::Arc<Service>,
    calls: Client,
    events: Client,
    id: ProfileId,
    request: u64,
}

impl Bench {
    async fn call(&mut self, method: &str, params: Value) -> Value {
        self.request += 1;
        self.calls.call(self.request, method, params).await
    }

    /// From now on every route leaves from `address`.
    async fn exit_at(&self, address: &str) -> TestServer {
        let echo = ip_echo(address).await;
        let mut settings = self.service.settings();
        settings.ip_check_services = vec![format!("http://127.0.0.1:{}/", echo.address.port())];
        self.service.set_settings(settings).expect("settings");
        echo
    }

    /// Starts and stops the profile: its values, and the keys of the warnings it raised.
    async fn run(&mut self) -> (Resolved, Vec<String>) {
        let profile = json!({"profile": self.id.0});
        self.call("profiles.start", profile.clone()).await;
        let seen = wait_states(&mut self.events, "running", 1, Duration::from_secs(60)).await;
        let warnings = seen
            .iter()
            .filter(|event| event["method"] == "profile.warning")
            .filter_map(|event| event["params"]["message_key"].as_str())
            .map(String::from)
            .collect();
        let (_, state) = self.service.profiles.get(&self.id).expect("state");
        let stopped = self.call("profiles.stop", profile).await;
        assert_eq!(stopped["result"]["status"], "stopped", "{stopped}");
        (state.resolved, warnings)
    }
}

async fn bench() -> Bench {
    let (service, server) = service("geo");
    // SAFETY of the test process: the only test of this binary; no host runs yet.
    unsafe { std::env::remove_var(lb_service::runtime::geo::OFFLINE) };
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/io/lb-geo/tests/fixtures/city-test.mmdb");
    let mut settings = service.settings();
    settings.geoip_database = Some(FilePath(fixture.to_string_lossy().into_owned()));
    service.set_settings(settings).expect("settings");
    let events = client(&server, &["profile.state", "profile.warning"]).await;
    let mut calls = client(&server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": "Berlin"}}))
        .await;
    let id = service.profiles.resolve("Berlin").expect("id");
    Bench {
        service,
        calls,
        events,
        id,
        request: 1,
    }
}

fn exit_of(resolved: &Resolved) -> (String, String) {
    let exit = resolved.exit.as_ref().expect("exit pinned");
    (exit.ips[0].to_string(), exit.country.0.clone())
}

fn pair(address: &str, country: &str) -> (String, String) {
    (address.into(), country.into())
}

#[tokio::test(flavor = "multi_thread")]
async fn geo_values_stay_with_the_place_and_follow_the_route() {
    let mut bench = bench().await;

    // The first start pins them, the second finds the same address and changes nothing.
    let _berlin = bench.exit_at("192.0.2.10").await;
    let (first, warnings) = bench.run().await;
    assert_eq!(exit_of(&first), pair("192.0.2.10", "DE"));
    let exit = first.exit.as_ref().expect("exit");
    assert_eq!(exit.city.as_deref(), Some("Berlin"));
    assert!(exit.udp, "direct routes carry UDP");
    assert_german(&bench.service, &bench.id, &first);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(bench.run().await.0, first, "pinned values stay");

    // Another address of the same place: only the address follows.
    let _redialled = bench.exit_at("192.0.2.77").await;
    let (second, warnings) = bench.run().await;
    assert_eq!(exit_of(&second), pair("192.0.2.77", "DE"));
    assert_eq!(
        (&second.at, &second.geolocation),
        (&first.at, &first.geolocation)
    );
    assert!(warnings.is_empty(), "{warnings:?}");

    // The profile gets a proxy that leaves in Los Angeles and carries no UDP.
    let proxy = socks5_proxy(ProxyOptions::default()).await;
    let url = format!("socks5://127.0.0.1:{}", proxy.address.port());
    let added = bench.call("proxies.add", json!({"url": url})).await;
    let network = json!({"proxy": added["result"]["id"]});
    let update = json!({"profile": bench.id.0, "network": network});
    bench.call("profiles.update", update).await;
    let _america = bench.exit_at("198.51.100.5").await;
    let (third, warnings) = bench.run().await;
    assert_eq!(exit_of(&third), pair("198.51.100.5", "US"));
    let zone = third.timezone.as_ref().expect("zone");
    assert_eq!(zone.0, "America/Los_Angeles");
    assert_eq!(third.languages.as_ref().expect("languages").0[0].0, "en-US");
    assert_eq!(third.quic, Some(false), "a proxy without UDP");
    assert!(warnings.is_empty(), "the user chose it: {warnings:?}");

    // The same proxy leaves in Japan now: the values follow, and the user is told.
    let _japan = bench.exit_at("203.0.113.5").await;
    let (fourth, warnings) = bench.run().await;
    assert_eq!(exit_of(&fourth), pair("203.0.113.5", "JP"));
    assert_eq!(fourth.timezone.as_ref().expect("zone").0, "Asia/Tokyo");
    assert_eq!(warnings, ["network.exit_moved"]);

    // Nobody answers: the values stay as they are.
    drop(bench.exit_at("192.0.2.10").await);
    assert_eq!(bench.run().await.0, fourth);
}
