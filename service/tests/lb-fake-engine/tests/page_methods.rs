//! The page-level methods through the service on the fake engine (WU-B4-08): every method of `pages`, `input`,
//! `clipboard`, `frames`, `dialogs`, `downloads` and `permissions` answers with a result valid against
//! `docs/api.schema.json` (or, with nothing to act on, the documented error); natural input reaches the engine as an
//! `input.schedule` that starts with a move.

mod support;

use std::collections::BTreeSet;
use std::time::Duration;

use jsonschema::Validator;
use lb_api::methods::{clipboard, dialogs, downloads, frames, input, pages, permissions};
use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

fn validator(root: &Value, schema: &Value) -> Validator {
    let mut document = json!({ "$schema": root["$schema"], "$defs": root["$defs"] });
    document
        .as_object_mut()
        .expect("object")
        .extend(schema.as_object().expect("schema").clone());
    jsonschema::validator_for(&document).expect("compiles")
}

/// The calls of the test: method, params without `profile` (`PAGE` and `FOLDER` are filled in), and the error kind
/// accepted instead of a result when there is nothing to act on.
const PLAN: &[(&str, &str, Option<&str>)] = &[
    ("pages.list", "{}", None),
    (
        "pages.open",
        r#"{"url": "https://example.com/login"}"#,
        None,
    ),
    (
        "pages.navigate",
        r#"{"url": "https://example.com/login"}"#,
        None,
    ),
    ("pages.reload", "{}", None),
    ("pages.back", "{}", None),
    ("pages.forward", "{}", None),
    ("pages.resize", r#"{"width": 1280, "height": 800}"#, None),
    ("pages.screenshot", "{}", None),
    (
        "pages.screenshot",
        r#"{"to": {"file": "FOLDER/shot.png"}}"#,
        None,
    ),
    ("pages.pdf", "{}", None),
    ("pages.activate", r#"{"page": "PAGE"}"#, None),
    ("input.move_to", r#"{"x": 400.0, "y": 300.0}"#, None),
    (
        "input.mouse",
        r#"{"event": {"action": "click", "x": 420.0, "y": 310.0}}"#,
        None,
    ),
    (
        "input.mouse",
        r#"{"event": {"action": "down", "x": 30.0, "y": 30.0}}"#,
        None,
    ),
    ("input.text", r#"{"text": "Hello"}"#, None),
    (
        "input.wheel",
        r#"{"event": {"x": 400.0, "y": 300.0, "delta_y": 300.0}}"#,
        None,
    ),
    (
        "input.key",
        r#"{"event": {"action": "press", "key": "Enter"}}"#,
        None,
    ),
    (
        "input.touch",
        r#"{"event": {"action": "start", "points": [{"id": 1, "x": 5.0, "y": 5.0}]}}"#,
        None,
    ),
    (
        "input.drag",
        r#"{"from": {"x": 10.0, "y": 10.0}, "to": {"x": 90.0, "y": 40.0}}"#,
        None,
    ),
    (
        "input.schedule",
        r#"{"events": [{"at_ms": 0, "event": {"kind": "key", "action": "press", "key": "a"}}]}"#,
        None,
    ),
    ("clipboard.set", r#"{"content": {"text": "copied"}}"#, None),
    ("clipboard.get", "{}", None),
    (
        "frames.open",
        r#"{"kind": "ring", "max_size": {"width": 320, "height": 240}}"#,
        None,
    ),
    (
        "dialogs.answer",
        r#"{"accept": true}"#,
        Some("invalid_state"),
    ),
    ("downloads.set_dir", r#"{"path": "FOLDER"}"#, None),
    ("downloads.list", "{}", None),
    (
        "downloads.cancel",
        r#"{"download": "d1"}"#,
        Some("not_found"),
    ),
    (
        "permissions.set",
        r#"{"origin": "https://example.com", "name": "geolocation", "state": "granted"}"#,
        None,
    ),
    ("pages.close", r#"{"page": "PAGE"}"#, None),
];

/// A running profile `name` of the fake engine; returns the client for calls.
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

/// Fails the test when a method of the page-level groups was not called.
fn assert_covered(covered: &BTreeSet<&str>) {
    let groups = [
        pages::METHODS,
        input::METHODS,
        clipboard::METHODS,
        frames::METHODS,
        dialogs::METHODS,
        downloads::METHODS,
        permissions::METHODS,
    ];
    let all: BTreeSet<&str> = groups
        .iter()
        .flat_map(|g| g.iter().map(|m| m.name))
        .collect();
    let missing: Vec<&&str> = all.difference(covered).collect();
    assert!(missing.is_empty(), "methods not called: {missing:?}");
}

/// Calls `method`, checks the answer against the schema, and returns it.
async fn checked(
    calls: &mut Client,
    id: u64,
    method: &str,
    params: Value,
    error: Option<&str>,
) -> Value {
    let root = lb_api::api_schema();
    let answer = calls.call(id, method, params).await;
    if let Some(kind) = error {
        assert_eq!(answer["error"]["data"]["kind"], kind, "{method}: {answer}");
        return answer;
    }
    let result = answer
        .get("result")
        .unwrap_or_else(|| panic!("{method} failed: {answer}"));
    let schema = &root["x-lba-methods"][method]["result"];
    let errors: Vec<String> = validator(&root, schema)
        .iter_errors(result)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{method} result: {errors:?}\n{result}");
    answer
}

#[tokio::test(flavor = "multi_thread")]
async fn every_page_level_method_answers_by_the_contract() {
    let (_service, server) = service("page-methods");
    let mut calls = running(&server, "Pages").await;
    let listed = calls
        .call(3, "pages.list", json!({"profile": "Pages"}))
        .await;
    let page = listed["result"]["pages"][0]["id"]
        .as_str()
        .expect("a first page")
        .to_string();
    let folder = std::env::temp_dir().join(format!("lb-page-methods-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let folder_text = folder.to_string_lossy().replace('\\', "/");
    let mut covered = BTreeSet::new();
    for (index, (method, params, error)) in PLAN.iter().enumerate() {
        let text = params
            .replace("PAGE", &page)
            .replace("FOLDER", &folder_text);
        let mut params: Value = serde_json::from_str(&text).expect("params");
        params["profile"] = json!("Pages");
        let answer = checked(&mut calls, 10 + index as u64, method, params, *error).await;
        if *method == "frames.open" {
            let close = json!({"profile": "Pages", "frames": answer["result"]["frames"]});
            checked(&mut calls, 100, "frames.close", close, None).await;
            covered.insert("frames.close");
        }
        covered.insert(*method);
    }
    assert!(
        folder.join("shot.png").exists(),
        "the screenshot went to the file"
    );
    let _ = std::fs::remove_dir_all(&folder);
    assert_covered(&covered);
}

#[tokio::test(flavor = "multi_thread")]
async fn natural_input_reaches_the_engine_as_a_schedule() {
    let (_service, server) = service("natural-input");
    let mut calls = running(&server, "Hand").await;
    let click = json!({"profile": "Hand", "event": {"action": "click", "x": 600.0, "y": 400.0}});
    checked(&mut calls, 3, "input.mouse", click, None).await;
    let inputs = json!({"profile": "Hand", "expression": "fake:inputs"});
    let echoed = calls.call(4, "script.evaluate", inputs).await;
    let received = &echoed["result"]["value"][0];
    assert_eq!(received["method"], "input.schedule", "{echoed}");
    let scheduled = received["params"]["events"].as_array().expect("events");
    assert!(scheduled.len() > 10, "a path of moves, then the click");
    assert_eq!(scheduled[0]["event"]["action"], "move");
    let last = scheduled.last().expect("an event");
    assert_eq!(
        (
            last["event"]["action"].as_str(),
            last["event"]["x"].as_f64()
        ),
        (Some("up"), Some(600.0))
    );
}
