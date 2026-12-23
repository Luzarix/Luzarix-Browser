//! Actions on elements through the service on the fake engine (WU-B5-04): the element is scrolled to with the wheel,
//! pointed at and pressed, text goes after what a field holds, lists take their options from the keyboard, a hidden
//! file input is opened by its label — all of it as input the engine plays; what cannot be acted on says why. The
//! page is `tests/fixtures/pages/order-form.json`.

mod support;

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

const ORDER: &str = "https://shop.example/order";

/// A running profile `name` that shows the order form.
async fn running(server: &lb_server::Server, name: &str, input: &str) -> Client {
    let mut events = client(server, &["profile.state"]).await;
    let mut calls = client(server, &[]).await;
    let create = json!({"meta": {"name": name}, "behavior": {"input": input}});
    result(calls.call(1, "profiles.create", create).await);
    result(
        calls
            .call(2, "profiles.start", json!({"profile": name}))
            .await,
    );
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    let order = json!({"profile": name, "url": ORDER});
    result(calls.call(3, "pages.navigate", order).await);
    calls
}

fn result(answer: Value) -> Value {
    let result = answer.get("result").cloned();
    result.unwrap_or_else(|| panic!("no result: {answer}"))
}

/// Every event the engine played for profile `name`, in order.
async fn played(calls: &mut Client, name: &str) -> Vec<Value> {
    let ask = json!({"profile": name, "expression": "fake:inputs"});
    let echoed = result(calls.call(90, "script.evaluate", ask).await);
    let schedules = echoed["value"].as_array().cloned().unwrap_or_default();
    let events = schedules
        .iter()
        .filter_map(|input| input["params"]["events"].as_array());
    events
        .flatten()
        .map(|event| event["event"].clone())
        .collect()
}

/// The keys pressed, with the modifiers held: `Control+a`.
fn keys(events: &[Value]) -> Vec<String> {
    let pressed = events
        .iter()
        .filter(|e| e["key"].is_string() && e["action"] == "down");
    pressed
        .map(|e| {
            let mut name = String::new();
            for held in e["modifiers"].as_array().into_iter().flatten() {
                name += held.as_str().unwrap_or_default();
                name += "+";
            }
            name + e["key"].as_str().unwrap_or_default()
        })
        .collect()
}

/// How many mouse events do `action`.
fn count(events: &[Value], action: &str) -> usize {
    let mouse = events.iter().filter(|e| e["button"].is_string());
    mouse.filter(|e| e["action"] == action).count()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_far_list_is_scrolled_to_opened_and_chosen_from() {
    let (_service, server) = service("element-select");
    let mut calls = running(&server, "Select", "natural").await;
    let germany = json!({"profile": "Select", "element": {"query": {"css": "#country"}}, "values": ["Germany"]});
    let taken = result(calls.call(4, "element.select", germany.clone()).await);
    assert_eq!(taken["selected"], json!(["de"]));
    let events = played(&mut calls, "Select").await;
    let wheel = events.iter().filter(|e| e["delta_y"].is_number()).count();
    assert!(
        wheel >= 5,
        "a page of 1500 px is scrolled in notches: {wheel}"
    );
    assert_eq!(keys(&events), ["ArrowDown", "ArrowDown", "Enter"]);

    result(calls.call(5, "element.select", germany).await);
    let again = played(&mut calls, "Select").await;
    assert_eq!(again.len(), events.len(), "a taken choice needs no input");

    let colours = json!({"profile": "Select", "element": {"query": {"css": "#colours"}}, "values": ["b", "Red"]});
    let taken = result(calls.call(6, "element.select", colours).await);
    assert_eq!(taken["selected"], json!(["r", "b"]));

    for (values, kind) in [
        (json!(["Atlantis"]), "not_found"),
        (json!(["cy"]), "not_actionable"),
    ] {
        let ask = json!({"profile": "Select", "element": {"ref": "f0:n3"}, "values": values});
        let answer = calls.call(7, "element.select", ask).await;
        assert_eq!(answer["error"]["data"]["kind"], kind, "{answer}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn text_goes_after_what_a_field_holds_or_replaces_it() {
    let (_service, server) = service("element-type");
    let mut calls = running(&server, "Type", "direct").await;
    let note = json!({"query": {"css": "#note"}});
    let more = json!({"profile": "Type", "element": note, "text": "Thanks"});
    result(calls.call(4, "element.type", more).await);
    let events = played(&mut calls, "Type").await;
    assert_eq!((count(&events, "move"), count(&events, "up")), (1, 1));
    assert_eq!(keys(&events), ["control+Control", "control+End"]);
    assert_eq!(events.last().expect("text")["text"], "Thanks");

    let other =
        json!({"profile": "Type", "element": note, "text": "Ab", "clear": true, "humanize": true});
    result(calls.call(5, "element.type", other).await);
    let typed = keys(&played(&mut calls, "Type").await[events.len()..]);
    let expected = [
        "control+Control",
        "control+a",
        "Backspace",
        "shift+Shift",
        "shift+A",
        "b",
    ];
    assert_eq!(typed, expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hidden_file_input_is_opened_by_its_label() {
    let (_service, server) = service("element-upload");
    let mut calls = running(&server, "Upload", "direct").await;
    let file = std::env::temp_dir().join(format!("lb-upload-{}.png", std::process::id()));
    std::fs::write(&file, "a scan").expect("a file to upload");
    let scan = json!({"profile": "Upload", "element": {"ref": "f0:n20"}, "files": [file]});
    result(calls.call(4, "element.upload", scan).await);
    let ask = json!({"profile": "Upload", "expression": "fake:inputs"});
    let echoed = result(calls.call(5, "script.evaluate", ask).await);
    let inputs = echoed["value"].as_array().expect("inputs");
    let methods = inputs
        .iter()
        .map(|i| i["method"].as_str().unwrap_or_default());
    let end: Vec<&str> = methods.rev().take(2).collect();
    assert_eq!(end, ["input.schedule", "element.files"], "{echoed}");
    let _ = std::fs::remove_file(&file);

    let missing =
        json!({"profile": "Upload", "element": {"ref": "f0:n21"}, "files": ["C:/no/such/file"]});
    let answer = calls.call(6, "element.upload", missing).await;
    assert_eq!(answer["error"]["data"]["kind"], "not_found", "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_cannot_be_acted_on_says_why() {
    let (_service, server) = service("element-blocked");
    let mut calls = running(&server, "Blocked", "direct").await;
    for (name, reason) in [("behind", "covered"), ("pay", "disabled")] {
        let css = format!("#{name}");
        let click =
            json!({"profile": "Blocked", "element": {"query": {"css": css}}, "timeout_ms": 300});
        let answer = calls.call(4, "element.click", click).await;
        let problem = &answer["error"];
        assert_eq!(problem["data"]["kind"], "not_actionable", "{answer}");
        let message = problem["message"].as_str().unwrap_or_default();
        assert!(message.contains(reason), "{message}");
    }
    let events = played(&mut calls, "Blocked").await;
    assert_eq!(count(&events, "down"), 0, "nothing was pressed: {events:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_keeps_to_its_time_when_the_engine_does_not_close() {
    let (_service, server) = service("slow-close");
    let mut calls = running(&server, "Slow", "direct").await;
    let slow = json!({"profile": "Slow", "url": "https://example.com/?fake:slow-close"});
    result(calls.call(4, "pages.navigate", slow).await);
    let begun = Instant::now();
    let stop = json!({"profile": "Slow", "timeout_ms": 1500});
    result(calls.call(5, "profiles.stop", stop).await);
    assert!(
        begun.elapsed() < Duration::from_secs(20),
        "stopped in {:?}",
        begun.elapsed()
    );
}
