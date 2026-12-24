//! Profiles started, stopped and killed through the service on real fake-engine processes.

mod support;

use std::time::Duration;

use serde_json::json;
use support::{client, service, wait_states};

#[tokio::test(flavor = "multi_thread")]
async fn fifty_profiles_start_and_stop() {
    let (service, server) = service("fifty");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    create_all(&mut calls).await;
    for number in 0..50 {
        let started = calls
            .call(
                100 + number,
                "profiles.start",
                json!({"profile": format!("P-{number:02}")}),
            )
            .await;
        assert_eq!(started["result"]["status"], "starting", "{started}");
    }
    wait_states(&mut events, "running", 50, Duration::from_secs(60)).await;
    let running = calls
        .call(
            200,
            "profiles.list",
            json!({"status": "running", "limit": 1000}),
        )
        .await;
    assert_eq!(running["result"]["total"], 50);
    assert_interface_language(&service, "P-00", "en-US");
    let again = calls
        .call(201, "profiles.start", json!({"profile": "P-00"}))
        .await;
    assert_eq!(again["error"]["data"]["kind"], "invalid_state");
    stop_all(&mut calls).await;
    let (_, state) = service
        .profiles
        .get(&service.profiles.resolve("P-07").expect("id"))
        .expect("state");
    assert_eq!(state.counters.starts, 1);
    assert!(state.counters.last_stopped_at.is_some());
    assert_eq!(service.running_count(), 0);
    assert!(
        service.gateway.routes().is_empty(),
        "routes end with their runs"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_whose_proxy_is_gone_does_not_start() {
    let (service, server) = service("proxy-gone");
    let mut calls = client(&server, &[]).await;
    let added = calls
        .call(
            1,
            "proxies.add",
            json!({"url": "socks5://203.0.113.5:1080"}),
        )
        .await;
    let proxy = added["result"]["id"].clone();
    let created = calls
        .call(
            2,
            "profiles.create",
            json!({"meta": {"name": "Proxied"}, "network": {"proxy": proxy}}),
        )
        .await;
    assert!(created.get("result").is_some(), "{created}");
    let record = service.proxies.all().expect("proxies").remove(0);
    assert_eq!(proxy, record.id.to_string());
    service
        .proxies
        .remove(record.id)
        .expect("removed behind the service's back");
    let refused = calls
        .call(3, "profiles.start", json!({"profile": "Proxied"}))
        .await;
    assert_eq!(refused["error"]["data"]["kind"], "not_found", "{refused}");
    assert!(service.gateway.routes().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_killed_profile_stops_at_once() {
    let (_service, server) = service("kill");
    let mut events = client(&server, &["profile.state", "page.*"]).await;
    let mut calls = client(&server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": "Victim"}}))
        .await;
    calls
        .call(2, "profiles.start", json!({"profile": "Victim"}))
        .await;
    let seen = wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
    assert!(
        seen.iter().any(|m| m["method"] == "page.created"),
        "engine events are passed through: {seen:?}"
    );
    let killed = calls
        .call(3, "profiles.kill", json!({"profile": "Victim"}))
        .await;
    assert_eq!(killed["result"]["status"], "stopped", "{killed}");
}

async fn create_all(calls: &mut support::Client) {
    for number in 0..50 {
        let created = calls
            .call(
                number,
                "profiles.create",
                json!({"meta": {"name": format!("P-{number:02}")}}),
            )
            .await;
        assert!(created.get("result").is_some(), "{created}");
    }
}

async fn stop_all(calls: &mut support::Client) {
    for number in 0..50 {
        let stopped = calls
            .call(
                300 + number,
                "profiles.stop",
                json!({"profile": format!("P-{number:02}")}),
            )
            .await;
        assert_eq!(stopped["result"]["status"], "stopped", "{stopped}");
    }
}

/// The host's `Local State` names the model's first language as Chrome's interface language.
fn assert_interface_language(service: &lb_service::Service, profile: &str, language: &str) {
    let id = service.profiles.resolve(profile).expect("id");
    let local_state = std::fs::read(service.layout.host_data(&id).join("Local State"))
        .expect("the host's Local State");
    let local_state: serde_json::Value = serde_json::from_slice(&local_state).expect("JSON");
    assert_eq!(local_state["intl"]["app_locale"], language);
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_the_last_window_stops_the_profile_cleanly() {
    let (service, server) = service("windows-closed");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let created = calls
        .call(1, "profiles.create", json!({"meta": {"name": "Visible"}}))
        .await;
    assert!(created.get("result").is_some(), "{created}");
    calls
        .call(
            2,
            "profiles.start",
            json!({"profile": "Visible", "window_mode": "visible"}),
        )
        .await;
    wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
    // The fake engine sends `host.windows_closed` as a user closing the window would.
    calls
        .call(
            3,
            "script.evaluate",
            json!({"profile": "Visible", "expression": "fake:close_windows"}),
        )
        .await;
    let seen = wait_states(&mut events, "stopped", 1, Duration::from_secs(30)).await;
    assert!(
        !seen.iter().any(|m| m["params"]["status"] == "crashed"),
        "a closed window is a stop, not a crash: {seen:?}"
    );
    assert_eq!(service.running_count(), 0);
    let (_, state) = service
        .profiles
        .get(&service.profiles.resolve("Visible").expect("id"))
        .expect("state");
    assert!(state.counters.last_stopped_at.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shutdown_stops_every_profile_cleanly_first() {
    let (service, server) = service("shutdown");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let names = ["One", "Two", "Three", "Idle"];
    for (number, name) in (1..).zip(names) {
        let created = calls
            .call(number, "profiles.create", json!({"meta": {"name": name}}))
            .await;
        assert!(created.get("result").is_some(), "{created}");
    }
    for (number, name) in (10..).zip(&names[..3]) {
        calls
            .call(number, "profiles.start", json!({"profile": name}))
            .await;
    }
    wait_states(&mut events, "running", 3, Duration::from_secs(60)).await;
    let refused = calls.call(20, "service.shutdown", json!({})).await;
    assert_eq!(refused["error"]["data"]["kind"], "busy", "{refused}");
    let ended = service.shutdown_requested();
    let answer = calls
        .call(21, "service.shutdown", json!({"stop_profiles": true}))
        .await;
    assert!(answer.get("result").is_some(), "{answer}");
    assert!(*ended.borrow(), "the service may end now");
    assert_eq!(service.running_count(), 0);
    let seen = wait_states(&mut events, "stopped", 3, Duration::from_secs(5)).await;
    assert!(
        !seen.iter().any(|m| m["params"]["status"] == "crashed"),
        "{seen:?}"
    );
    for name in &names[..3] {
        let id = service.profiles.resolve(name).expect("id");
        let digest = service.layout.profile(&id).join("digest.json");
        assert!(digest.exists(), "{name} was stopped, not killed");
    }
    let late = calls
        .call(22, "profiles.start", json!({"profile": "Idle"}))
        .await;
    assert_eq!(late["error"]["data"]["kind"], "invalid_state", "{late}");
}
