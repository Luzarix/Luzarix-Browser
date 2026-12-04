//! A host that keeps crashing: `crashed` events, restarts within the policy, then it stays down.

mod support;

use std::time::Duration;

use serde_json::json;
use support::{client, service};

#[tokio::test(flavor = "multi_thread")]
async fn crashes_restart_within_the_policy() {
    // SAFETY of the test process: this binary holds only this test.
    unsafe { std::env::set_var("LB_FAKE_ENGINE_FAULT", "crash-after:400") };
    let (service, server) = service("crash");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": "Fragile"}}))
        .await;
    calls
        .call(2, "profiles.start", json!({"profile": "Fragile"}))
        .await;
    let mut crashes = 0;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    while crashes < 4 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "only {crashes} crashes seen"
        );
        let message = events.receive().await;
        if message["params"]["status"] == "crashed" {
            crashes += 1;
            assert!(
                message["params"]["error"]
                    .as_str()
                    .is_some_and(|e| e.contains("exited on its own"))
            );
        }
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(
        service.running_count(),
        0,
        "three restarts, then the profile stays down"
    );
    let listed = calls
        .call(3, "profiles.list", json!({"status": "crashed"}))
        .await;
    assert_eq!(listed["result"]["total"], 1);
}
