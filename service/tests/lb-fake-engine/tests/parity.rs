//! The parity tool through the service on the fake engine (WU-B4-08): its collector runs as `script.evaluate` in an
//! isolated world, and one profile collected in `offscreen` and in `visible` mode compares equal.

mod support;

use std::time::Duration;

use lb_parity::{Options, Signals, compare, request, signals};
use serde_json::json;
use support::{Client, client, service, wait_states};

/// Starts `profile` in `mode`, collects its signals and stops it.
async fn collect_in(
    server: &lb_server::Server,
    calls: &mut Client,
    profile: &str,
    mode: &str,
) -> Signals {
    let mut events = client(server, &["profile.state"]).await;
    let started = calls
        .call(
            10,
            "profiles.start",
            json!({"profile": profile, "window_mode": mode}),
        )
        .await;
    assert!(started.get("result").is_some(), "{started}");
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    let (method, params) = request(profile, None);
    assert_eq!(params["world"], "isolated", "never in the page's own world");
    let answer = calls.call(11, method, params).await;
    let collected = signals(&answer["result"]).expect("signals");
    calls
        .call(12, "profiles.stop", json!({"profile": profile}))
        .await;
    collected
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_compares_equal_in_both_window_modes() {
    let (_service, server) = service("parity");
    let mut calls = client(&server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": "Twin"}}))
        .await;
    let offscreen = collect_in(&server, &mut calls, "Twin", "offscreen").await;
    let visible = collect_in(&server, &mut calls, "Twin", "visible").await;
    let report = compare(&visible, &offscreen, Options::default());
    assert!(
        report.passed(),
        "{}",
        report.to_markdown("visible", "offscreen")
    );
    assert!(report.compared >= 30, "{} signals", report.compared);
    assert_eq!(offscreen["focus.visibilityState"], "visible");
}
