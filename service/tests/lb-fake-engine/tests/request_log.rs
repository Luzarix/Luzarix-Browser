//! `network.log.subscribe` through the service: the log reaches only the connections that asked for it, a request says
//! which page or worker made it, and `lbctl network` prints and rules them.

mod support;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use support::command_line::Environment;
use support::{Client, client, service, wait_states};

const COMPONENTS: &str = "https://shop.example/components";

/// A running profile `name`; returns a client for calls (listening to no events).
async fn running(server: &lb_server::Server, name: &str) -> Client {
    let mut events = client(server, &["profile.state"]).await;
    let mut calls = client(server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": name}}))
        .await;
    calls
        .call(2, "profiles.start", json!({"profile": name}))
        .await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    calls
}

fn result(answer: Value) -> Value {
    answer
        .get("result")
        .cloned()
        .unwrap_or_else(|| panic!("no result: {answer}"))
}

/// The next message within `limit`, or `None`.
async fn next(client: &mut Client, limit: Duration) -> Option<Value> {
    tokio::time::timeout(limit, client.receive()).await.ok()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_request_log_reaches_only_the_connection_that_asked() {
    let (_service, server) = service("network-log");
    let mut calls = running(&server, "Net").await;
    let mut asking = client(&server, &["network.request"]).await;
    let mut other = client(&server, &["network.request"]).await;
    let on = json!({"profile": "Net", "enabled": true, "url_contains": "example.com"});
    result(asking.call(3, "network.log.subscribe", on).await);

    let login = json!({"profile": "Net", "url": "https://example.com/login"});
    result(calls.call(4, "pages.navigate", login.clone()).await);
    let event = next(&mut asking, Duration::from_secs(5))
        .await
        .expect("the asking connection gets the request");
    assert_eq!(
        (event["method"].as_str(), event["params"]["url"].as_str()),
        (Some("network.request"), Some("https://example.com/login"))
    );
    assert!(
        next(&mut other, Duration::from_millis(800)).await.is_none(),
        "the other connection did not ask"
    );

    let elsewhere = json!({"profile": "Net", "url": COMPONENTS});
    result(calls.call(5, "pages.navigate", elsewhere).await);
    assert!(
        next(&mut asking, Duration::from_millis(800))
            .await
            .is_none(),
        "filtered out by url_contains"
    );

    let off = json!({"profile": "Net", "enabled": false});
    result(asking.call(6, "network.log.subscribe", off).await);
    result(calls.call(7, "pages.navigate", login).await);
    assert!(
        next(&mut asking, Duration::from_millis(800))
            .await
            .is_none(),
        "the log is off"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_of_a_worker_names_it_and_no_page() {
    let (_service, server) = service("network-log-workers");
    let mut calls = running(&server, "Net").await;
    let mut asking = client(&server, &["network.request"]).await;
    result(
        asking
            .call(
                3,
                "network.log.subscribe",
                json!({"profile": "Net", "enabled": true}),
            )
            .await,
    );
    let url = "https://shop.example/with-service-worker";
    result(
        calls
            .call(4, "pages.navigate", json!({"profile": "Net", "url": url}))
            .await,
    );

    let wait = Duration::from_secs(5);
    let of_worker = next(&mut asking, wait).await.expect("the worker's request");
    let params = &of_worker["params"];
    assert_eq!(params["worker"]["kind"], "service", "{params}");
    assert_eq!(params["worker"]["url"], format!("{url}/sw.js"), "{params}");
    assert!(params.get("page").is_none(), "{params}");
    let of_page = next(&mut asking, wait).await.expect("the page's request");
    assert!(of_page["params"]["page"].is_string(), "{of_page}");
    assert!(of_page["params"].get("worker").is_none(), "{of_page}");
}

#[test]
fn requests_and_rules_over_the_command_line() {
    let env = Environment::new("network", 30);
    env.lbctl(&["profiles", "create", "Web"]);
    env.start_and_wait("Web");
    let header = ["--header", "*://a.example/*", "X-One=1"];
    let removed = ["--header", "*://a.example/*", "Accept-Language="];
    let mut rules = vec!["network", "rules", "Web", "--block", "*://ads.example/*"];
    rules.extend(header.iter().chain(&removed));
    assert_eq!(env.lbctl(&rules)["count"], 2, "one rule per pattern");
    assert_eq!(env.lbctl(&["network", "rules", "Web"])["count"], 0);

    // The command prints a request when there is one: pages are opened until it has.
    let printed = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !printed.load(Ordering::Acquire) {
                env.lbctl(&["pages", "navigate", "Web", COMPONENTS]);
                std::thread::sleep(Duration::from_millis(300));
            }
        });
        let (mut following, request) =
            env.lbctl_staying(&["network", "log", "Web", "--contains", "shop.example"]);
        printed.store(true, Ordering::Release);
        following.kill().expect("it was still there");
        following.wait().expect("ended");
        assert_eq!(request["url"], COMPONENTS, "{request}");
        assert_eq!(request["status"], 200, "{request}");
    });
    env.lbctl(&["profiles", "stop", "Web"]);
    env.lbctl(&["service", "shutdown"]);
}
