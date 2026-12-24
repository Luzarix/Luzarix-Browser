//! A page whose process ended unexpectedly: the engine's `host.child_crashed` becomes `page.crashed` for the clients,
//! the profile goes on, and the page works again after the next navigation.

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::{client, service, wait_states};

#[tokio::test(flavor = "multi_thread")]
async fn a_crashed_page_is_told_and_comes_back() {
    let (_service, server) = service("page-crash");
    let mut states = client(&server, &["profile.state"]).await;
    let mut crashes = client(&server, &["page.crashed"]).await;
    let mut calls = client(&server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": "Tab"}}))
        .await;
    calls
        .call(2, "profiles.start", json!({"profile": "Tab"}))
        .await;
    wait_states(&mut states, "running", 1, Duration::from_secs(60)).await;
    let first = navigate(&mut calls, 3, "https://example.com/").await;
    let page = &first["result"]["page"]["id"];
    assert!(page.is_string(), "{first}");
    let refused = navigate(&mut calls, 4, "chrome://crash").await;
    assert_eq!(
        refused["error"]["data"]["kind"], "navigation_failed",
        "{refused}"
    );
    let told = crashes.receive().await;
    assert_eq!(told["method"], "page.crashed", "{told}");
    assert_eq!(told["params"]["page"], *page, "{told}");
    assert!(told["params"]["profile"].is_string(), "{told}");
    let again = navigate(&mut calls, 5, "https://example.com/").await;
    assert_eq!(again["result"]["page"]["id"], *page, "{again}");
    let listed = calls
        .call(6, "profiles.list", json!({"status": "running"}))
        .await;
    assert_eq!(listed["result"]["total"], 1, "the profile goes on");
}

async fn navigate(calls: &mut support::Client, id: u64, url: &str) -> Value {
    let params = json!({"profile": "Tab", "url": url});
    calls.call(id, "pages.navigate", params).await
}
