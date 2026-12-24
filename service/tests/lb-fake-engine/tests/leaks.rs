//! `profiles.check_leaks` on the fake engine: every check gives a verdict, the tab it opened is gone afterwards, and a
//! stopped profile is refused.

#![cfg(windows)]

mod support;

use std::time::Duration;

use serde_json::json;
use support::{client, service, wait_states};

#[tokio::test(flavor = "multi_thread")]
async fn a_running_profile_is_checked_and_left_as_it_was() {
    let (_service, server) = service("leaks");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let target = json!({"profile": "L"});
    calls
        .call(1, "profiles.create", json!({"meta": {"name": "L"}}))
        .await;
    let refused = calls.call(2, "profiles.check_leaks", target.clone()).await;
    assert_eq!(
        refused["error"]["data"]["kind"], "invalid_state",
        "{refused}"
    );
    calls.call(3, "profiles.start", target.clone()).await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    let before = calls.call(4, "pages.list", target.clone()).await;
    let answer = calls.call(5, "profiles.check_leaks", target.clone()).await;
    let report = &answer["result"];
    let findings = report["findings"].as_array().expect("findings");
    let checks: Vec<&str> = findings
        .iter()
        .filter_map(|finding| finding["check"].as_str())
        .collect();
    assert_eq!(checks, ["connections", "webrtc", "dns"], "{answer}");
    assert_eq!(findings[0]["verdict"], "ok", "{answer}");
    assert_eq!(findings[1]["verdict"], "ok", "{answer}");
    // Without the DNS client service there is nothing to look into.
    assert_ne!(findings[2]["verdict"], "leak", "{answer}");
    let after = calls.call(6, "pages.list", target.clone()).await;
    assert_eq!(before["result"], after["result"], "the tab is closed again");
    calls.call(7, "profiles.stop", target).await;
}
