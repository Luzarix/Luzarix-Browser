//! The tracer API through the service on the fake engine (WU-B5-06): every method of `tracer`, `element` and
//! `network` answers by the contract; queries, hit tests and clicks work on a recorded page with open and closed shadow
//! trees and a cross-site frame (`tests/fixtures/pages/shadow-dom.json`, recorded from the engine's own tracer).

mod support;

use std::collections::BTreeSet;
use std::time::Duration;

use lb_api::methods::{element, network, tracer};
use serde_json::{Value, json};
use support::contract::checked;
use support::{Client, client, service, wait_states};

const COMPONENTS: &str = "https://shop.example/components";

/// The calls of the contract test: method, params without `profile` (`FOLDER` is filled in), and the error kind
/// accepted instead of a result.
const PLAN: &[(&str, &str, Option<&str>)] = &[
    // The active page shows the recorded login form (`tests/fixtures/pages/login-form.json`).
    (
        "pages.navigate",
        r#"{"url": "https://example.com/login"}"#,
        None,
    ),
    ("tracer.snapshot", "{}", None),
    ("tracer.snapshot", r#"{"format": "text"}"#, None),
    (
        "tracer.snapshot",
        r#"{"format": "text", "scope": "text"}"#,
        None,
    ),
    (
        "tracer.query",
        r#"{"query": {"role": {"role": "textbox", "name": "email"}}}"#,
        None,
    ),
    ("tracer.at_point", r#"{"x": 700.0, "y": 450.0}"#, None),
    ("tracer.diff", r#"{"since": 3}"#, None),
    ("tracer.watch", r#"{"min_interval_ms": 200}"#, None),
    ("tracer.unwatch", r#"{"watch": "w1"}"#, None),
    ("element.click", r#"{"element": {"ref": "f0:n10"}}"#, None),
    (
        "element.click",
        r#"{"element": {"ref": "f0:n999"}}"#,
        Some("not_found"),
    ),
    (
        "element.type",
        r##"{"element": {"query": {"css": "#email"}}, "text": "ann@example.com"}"##,
        None,
    ),
    ("element.hover", r#"{"element": {"ref": "f0:n12"}}"#, None),
    ("element.focus", r#"{"element": {"ref": "f0:n7"}}"#, None),
    (
        "element.scroll_into_view",
        r#"{"element": {"ref": "f0:n12"}}"#,
        None,
    ),
    (
        "element.screenshot",
        r#"{"element": {"query": {"text": {"text": "Sign in"}}}}"#,
        None,
    ),
    // A form with lists and a file (`tests/fixtures/pages/order-form.json`).
    (
        "pages.navigate",
        r#"{"url": "https://shop.example/order"}"#,
        None,
    ),
    (
        "element.select",
        r#"{"element": {"ref": "f0:n3"}, "values": ["de"]}"#,
        None,
    ),
    (
        "element.upload",
        r#"{"element": {"ref": "f0:n21"}, "files": ["FOLDER/scan.png"]}"#,
        None,
    ),
    (
        "network.log.subscribe",
        r#"{"enabled": true, "url_contains": "example"}"#,
        None,
    ),
    ("network.log.subscribe", r#"{"enabled": false}"#, None),
    (
        "network.rules.set",
        r#"{"rules": [{"url_pattern": "*://ads.example/*", "action": "block"}]}"#,
        None,
    ),
];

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

#[tokio::test(flavor = "multi_thread")]
async fn queries_and_actions_reach_shadow_trees_and_frames() {
    let (_service, server) = service("tracer-methods");
    let mut calls = running(&server, "Shadow").await;
    let navigate = json!({"profile": "Shadow", "url": COMPONENTS});
    result(calls.call(3, "pages.navigate", navigate).await);

    let query =
        json!({"profile": "Shadow", "query": {"role": {"role": "textbox", "name": "code"}}});
    let found = result(calls.call(4, "tracer.query", query).await);
    assert_eq!(found["nodes"][0]["shadow"], "closed", "{found}");

    let point = json!({"profile": "Shadow", "x": 60.0, "y": 250.0});
    let hit = result(calls.call(5, "tracer.at_point", point).await);
    assert_eq!(
        (hit["node"]["ref"].as_str(), hit["node"]["shadow"].as_str()),
        (Some("f0:n42"), Some("open"))
    );

    let css = json!({"profile": "Shadow", "query": {"css": "#terms"}});
    let terms = result(calls.call(6, "tracer.query", css).await);
    assert_eq!(
        terms["nodes"][0]["ref"], "f2:n15",
        "a node of the cross-site frame"
    );

    let click = json!({"profile": "Shadow", "element": {"query": {"role": {"role": "link", "name": "Terms"}}}});
    result(calls.call(7, "element.click", click).await);
    let inputs = json!({"profile": "Shadow", "expression": "fake:inputs"});
    let echoed = result(calls.call(8, "script.evaluate", inputs).await);
    let played = echoed["value"].as_array().expect("inputs");
    let last = played.last().expect("a click")["params"]["events"].clone();
    let press = &last[0]["event"];
    assert_eq!(press["action"], "down");
    assert!((605.0..=625.0).contains(&press["x"].as_f64().unwrap_or_default()));

    let missing =
        json!({"profile": "Shadow", "element": {"query": {"text": {"text": "no such text"}}}});
    let answer = calls.call(9, "element.hover", missing).await;
    assert_eq!(answer["error"]["data"]["kind"], "not_found", "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn every_tracer_element_and_network_method_answers_by_the_contract() {
    let (_service, server) = service("tracer-contract");
    let mut calls = running(&server, "Contract").await;
    let folder = std::env::temp_dir().join(format!("lb-tracer-methods-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    std::fs::write(folder.join("scan.png"), "a scan").expect("a file to upload");
    let folder_text = folder.to_string_lossy().replace('\\', "/");
    let mut covered = BTreeSet::new();
    for (index, (method, params, error)) in PLAN.iter().enumerate() {
        let mut params: Value =
            serde_json::from_str(&params.replace("FOLDER", &folder_text)).expect("params");
        params["profile"] = json!("Contract");
        checked(&mut calls, 10 + index as u64, method, params, *error).await;
        covered.insert(*method);
    }
    let _ = std::fs::remove_dir_all(&folder);
    let groups = [tracer::METHODS, element::METHODS, network::METHODS];
    let missing: Vec<&str> = groups
        .iter()
        .flat_map(|g| g.iter().map(|m| m.name))
        .filter(|name| !covered.contains(name))
        .collect();
    assert!(missing.is_empty(), "methods not called: {missing:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_service_makes_the_text_forms() {
    let (_service, server) = service("tracer-text");
    let mut calls = running(&server, "Text").await;
    let navigate = json!({"profile": "Text", "url": "https://example.com/login"});
    result(calls.call(3, "pages.navigate", navigate).await);

    let compact = json!({"profile": "Text", "format": "text"});
    let answer = result(calls.call(4, "tracer.snapshot", compact).await);
    let text = answer["text"].as_str().expect("text");
    assert!(text.contains("f0:n10 button \"Sign in\""), "{text}");
    assert!(answer.get("model").is_none(), "one form at a time");

    let readable = json!({"profile": "Text", "format": "text", "scope": "text"});
    let answer = result(calls.call(5, "tracer.snapshot", readable).await);
    let text = answer["text"].as_str().expect("text");
    assert!(text.starts_with("page \"Sign in"), "{text}");
    assert!(!text.contains("f0:n10"), "no references: {text}");
}
