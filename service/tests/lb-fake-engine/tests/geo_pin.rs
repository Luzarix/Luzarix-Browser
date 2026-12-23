//! Geo values: resolved through the profile's route before its first run (exit IP service, GeoIP database), pinned
//! in `state.json`, and not looked up again at later starts.

mod support;

use std::time::Duration;

use lb_api::common::delivery::FilePath;
use lb_profile_schema::ProfileId;
use lb_profile_schema::resolved::Resolved;
use lb_service::Service;
use lb_test_proxies::ip_echo::ip_echo;
use serde_json::json;
use support::{client, service, wait_states};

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

#[tokio::test(flavor = "multi_thread")]
async fn geo_values_are_pinned_at_the_first_start() {
    let (service, server) = service("geo");
    // SAFETY of the test process: the only test of this binary; no host runs yet.
    unsafe { std::env::remove_var(lb_service::runtime::geo::OFFLINE) };
    let echo = ip_echo("192.0.2.10").await;
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/io/lb-geo/tests/fixtures/city-test.mmdb");
    let mut settings = service.settings();
    settings.ip_check_services = vec![format!("http://127.0.0.1:{}/", echo.address.port())];
    settings.geoip_database = Some(FilePath(fixture.to_string_lossy().into_owned()));
    service.set_settings(settings).expect("settings");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": "Berlin"}}))
        .await;
    let id = service.profiles.resolve("Berlin").expect("id");
    let mut pinned = None;
    for round in 0..2u64 {
        calls
            .call(10 + round, "profiles.start", json!({"profile": "Berlin"}))
            .await;
        wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
        let (_, state) = service.profiles.get(&id).expect("state");
        let resolved = state.resolved.clone();
        let exit = resolved.exit.as_ref().expect("exit pinned");
        assert_eq!(
            exit.ips,
            vec!["192.0.2.10".parse::<std::net::IpAddr>().expect("ip")]
        );
        assert_eq!(
            (exit.country.0.as_str(), exit.city.as_deref()),
            ("DE", Some("Berlin"))
        );
        assert!(exit.udp, "direct routes carry UDP");
        assert_german(&service, &id, &resolved);
        if let Some(first) = &pinned {
            assert_eq!(first, &resolved, "pinned values stay");
        }
        pinned = Some(resolved);
        let stopped = calls
            .call(20 + round, "profiles.stop", json!({"profile": "Berlin"}))
            .await;
        assert_eq!(stopped["result"]["status"], "stopped", "{stopped}");
    }
    assert_eq!(echo.seen.all().len(), 1, "looked up once");
}
