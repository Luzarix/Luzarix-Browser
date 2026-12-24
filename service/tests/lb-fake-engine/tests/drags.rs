//! `input.drag` through the service on the fake engine: one schedule with the button held on the way; files come into
//! the window first, and a file that is not there is refused before anything moves.

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

async fn running(server: &lb_server::Server, name: &str) -> Client {
    let mut events = client(server, &["profile.state"]).await;
    let mut calls = client(server, &[]).await;
    let create = json!({"meta": {"name": name}, "behavior": {"input": "direct"}});
    calls.call(1, "profiles.create", create).await;
    calls
        .call(2, "profiles.start", json!({"profile": name}))
        .await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    calls
}

/// The input calls the engine of profile `name` got, in order.
async fn inputs(calls: &mut Client, name: &str) -> Vec<Value> {
    let ask = json!({"profile": name, "expression": "fake:inputs"});
    let echoed = calls.call(90, "script.evaluate", ask).await;
    let value = echoed["result"]["value"].as_array().cloned();
    value.unwrap_or_else(|| panic!("no inputs: {echoed}"))
}

fn actions(schedule: &Value) -> Vec<&str> {
    let events = schedule["params"]["events"].as_array().expect("events");
    let actions = events.iter().map(|event| event["event"]["action"].as_str());
    actions.map(Option::unwrap_or_default).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_drag_is_one_schedule() {
    let (_service, server) = service("drag-point");
    let mut calls = running(&server, "Drag").await;
    let drag =
        json!({"profile": "Drag", "from": {"x": 10.0, "y": 10.0}, "to": {"x": 90.0, "y": 40.0}});
    let answer = calls.call(3, "input.drag", drag).await;
    assert_eq!(answer["result"], json!({}), "{answer}");
    let sent = inputs(&mut calls, "Drag").await;
    assert_eq!(sent.len(), 1, "{sent:?}");
    let played = actions(&sent[0]);
    assert_eq!(played[..2], ["move", "down"]);
    assert_eq!(played.last(), Some(&"up"));
    assert!(played[2..played.len() - 1].iter().all(|a| *a == "move"));
}

#[tokio::test(flavor = "multi_thread")]
async fn files_come_with_the_pointer() {
    let (_service, server) = service("drag-files");
    let mut calls = running(&server, "Files").await;
    let file = std::env::temp_dir().join(format!("lb-drop-{}.txt", std::process::id()));
    std::fs::write(&file, "dropped").expect("a file to drop");
    let target = json!({"x": 300.0, "y": 200.0});
    let drop = json!({"profile": "Files", "from": target, "to": target, "files": [file]});
    let answer = calls.call(3, "input.drag", drop).await;
    assert_eq!(answer["result"], json!({}), "{answer}");
    let _ = std::fs::remove_file(&file);
    let sent = inputs(&mut calls, "Files").await;
    let methods: Vec<&Value> = sent.iter().map(|input| &input["method"]).collect();
    assert_eq!(methods, ["input.carry", "input.schedule"]);
    assert_eq!(sent[0]["params"]["files"], json!([file]));
    assert!(!actions(&sent[1]).contains(&"down"), "{sent:?}");

    let missing =
        json!({"profile": "Files", "from": target, "to": target, "files": ["C:/no/such/file"]});
    let answer = calls.call(4, "input.drag", missing).await;
    assert_eq!(answer["error"]["data"]["kind"], "not_found", "{answer}");
    assert_eq!(inputs(&mut calls, "Files").await.len(), 2);
}
