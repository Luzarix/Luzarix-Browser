//! A stop of a profile whose engine has not connected yet does not wait for it: the start ends, and its process too.

mod support;

use std::time::{Duration, Instant};

use serde_json::json;
use support::{client, service, wait_states};

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_ends_a_start_that_is_not_done() {
    // SAFETY of the test process: this binary holds only this test.
    unsafe { std::env::set_var("LB_FAKE_ENGINE_FAULT", "slow-start:120000") };
    let (service, server) = service("stop-while-starting");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let create = json!({"meta": {"name": "Early"}});
    calls.call(1, "profiles.create", create).await;
    let profile = json!({"profile": "Early"});
    calls.call(2, "profiles.start", profile.clone()).await;
    wait_states(&mut events, "starting", 1, Duration::from_secs(20)).await;
    // The engine is there by now, silent.
    tokio::time::sleep(Duration::from_secs(1)).await;

    let begun = Instant::now();
    let answer = calls.call(3, "profiles.stop", profile.clone()).await;
    assert!(answer.get("result").is_some(), "{answer}");
    assert!(
        begun.elapsed() < Duration::from_secs(10),
        "stopped in {:?}",
        begun.elapsed()
    );
    let info = calls.call(4, "profiles.get", profile).await;
    assert_eq!(info["result"]["status"], "stopped", "{info}");
    assert!(info["result"]["error"].is_null(), "{info}");
    assert_eq!(service.running_count(), 0);
}
