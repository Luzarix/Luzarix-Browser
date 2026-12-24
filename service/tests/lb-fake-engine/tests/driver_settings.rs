//! The settings of the graphics driver a profile claims, from the profile to its host (ADR 0012).

mod support;

use std::time::Duration;

use serde_json::json;
use support::{client, service, wait_states};

/// The host starts with the filtering the profile's graphics driver forces (ADR 0012): the fake engine refuses a
/// profile of another level, as the engine does.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_starts_with_the_driver_settings_of_its_profile() {
    let (_service, server) = service("driver-settings");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": "Sharp"}}))
        .await;
    let read = calls
        .call(2, "profiles.get", json!({"profile": "Sharp"}))
        .await;
    let mut device = read["result"]["profile"]["device"].clone();
    device["graphics_driver"] = json!({"anisotropic_filtering": "x8"});
    let updated = calls
        .call(
            3,
            "profiles.update",
            json!({"profile": "Sharp", "device": device}),
        )
        .await;
    assert!(updated.get("result").is_some(), "{updated}");
    calls
        .call(4, "profiles.start", json!({"profile": "Sharp"}))
        .await;
    wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
}
