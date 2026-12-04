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
    wait_states(&mut events, "running", 50, Duration::from_secs(120)).await;
    let running = calls
        .call(
            200,
            "profiles.list",
            json!({"status": "running", "limit": 1000}),
        )
        .await;
    assert_eq!(running["result"]["total"], 50);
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
