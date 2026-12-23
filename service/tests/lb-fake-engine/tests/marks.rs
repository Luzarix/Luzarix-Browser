//! `tracer.snapshot` with `marks` through the service on the fake engine: the service names the boxes out of the page
//! model, the engine gives the picture.

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::{client, service, wait_states};

fn result(answer: Value) -> Value {
    answer
        .get("result")
        .cloned()
        .unwrap_or_else(|| panic!("no result: {answer}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_marked_picture_names_what_can_be_acted_on() {
    let (_service, server) = service("tracer-marks");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let create = json!({"meta": {"name": "Marks"}});
    calls.call(1, "profiles.create", create).await;
    let start = json!({"profile": "Marks"});
    calls.call(2, "profiles.start", start).await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    let navigate = json!({"profile": "Marks", "url": "https://example.com/login"});
    result(calls.call(3, "pages.navigate", navigate).await);
    let ask = json!({"profile": "Marks", "format": "text", "marks": true});
    let taken = result(calls.call(4, "tracer.snapshot", ask).await);
    assert_eq!(taken["marks"]["format"], "webp", "{taken}");
    assert!(taken["text"].is_string(), "{taken}");

    let ask = json!({"profile": "Marks", "expression": "fake:inputs"});
    let inputs = result(calls.call(5, "script.evaluate", ask).await)["value"].clone();
    let marks = inputs[0]["params"]["marks"].as_array().cloned();
    let marks = marks.unwrap_or_else(|| panic!("no marks: {inputs}"));
    let labels: Vec<&str> = marks.iter().filter_map(|m| m["label"].as_str()).collect();
    assert_eq!(labels, ["f0:n5", "f0:n7", "f0:n8", "f0:n10", "f0:n12"]);
    let button = json!({"x": 620.0, "y": 440.0, "width": 360.0, "height": 44.0});
    assert_eq!(marks[3]["box"], button);
}
