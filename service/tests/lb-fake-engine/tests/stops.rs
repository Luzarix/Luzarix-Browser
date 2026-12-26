//! A stop of a profile whose engine does not close its context: it ends in its time, and from its beginning on the
//! profile's pages take no calls.

mod support;

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

const LIMIT_MS: u32 = 1500;

fn result(answer: &Value) -> &Value {
    answer
        .get("result")
        .unwrap_or_else(|| panic!("no result: {answer}"))
}

/// A running profile `Slow` with a page that keeps its context from closing.
async fn running(calls: &mut Client, events: &mut Client) {
    let create = json!({"meta": {"name": "Slow"}});
    result(&calls.call(1, "profiles.create", create).await);
    let start = json!({"profile": "Slow"});
    result(&calls.call(2, "profiles.start", start).await);
    wait_states(events, "running", 1, Duration::from_secs(60)).await;
    let slow = json!({"profile": "Slow", "url": "https://example.com/?fake:slow-close"});
    result(&calls.call(3, "pages.navigate", slow).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_keeps_to_its_time_and_the_pages_take_no_calls() {
    let (_service, server) = service("slow-close");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let mut other = client(&server, &[]).await;
    running(&mut calls, &mut events).await;

    let begun = Instant::now();
    let stop = json!({"profile": "Slow", "timeout_ms": LIMIT_MS});
    let stopping = tokio::spawn(async move { calls.call(4, "profiles.stop", stop).await });
    wait_states(&mut events, "stopping", 1, Duration::from_secs(20)).await;
    let answer = other
        .call(1, "pages.list", json!({"profile": "Slow"}))
        .await;
    assert_eq!(answer["error"]["data"]["kind"], "invalid_state", "{answer}");
    assert!(!stopping.is_finished(), "asked after the stop");

    result(&stopping.await.expect("stopped"));
    assert!(
        begun.elapsed() < Duration::from_secs(20),
        "stopped in {:?}",
        begun.elapsed()
    );
}
