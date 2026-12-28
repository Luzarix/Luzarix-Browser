//! The recorded sessions of `docs/reference/examples/api-*.json` replayed against the server: with handlers that give
//! the recorded outcomes, every response the server writes equals the recorded one (ids, request ids, results, errors).

mod support;

use std::collections::BTreeMap;
use std::path::PathBuf;

use lb_server::{HandlerFuture, MethodTable};
use serde_json::{Value, json};
use support::{Client, server};

fn sessions() -> Vec<(String, Vec<Value>)> {
    let folder =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/reference/examples");
    let mut all = Vec::new();
    for entry in std::fs::read_dir(folder).expect("examples") {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .to_string();
        if name.starts_with("api-") && name.ends_with(".json") {
            all.push((
                name,
                serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json"),
            ));
        }
    }
    all
}

/// Recorded answers by request id, and the requests in order.
fn split(items: &[Value]) -> (BTreeMap<String, Value>, Vec<Value>) {
    let mut answers = BTreeMap::new();
    let mut requests = Vec::new();
    for item in items {
        let message = &item["message"];
        if item["from"] == "client" {
            requests.push(message.clone());
        } else if message.get("id").is_some() {
            answers.insert(message["id"].to_string(), message.clone());
        }
    }
    (answers, requests)
}

/// A handler for every recorded method that answers with the recorded outcome of the call's id.
fn recorded_table(answers: &BTreeMap<String, Value>, requests: &[Value]) -> MethodTable {
    let mut table = MethodTable::new();
    let mut by_method: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    for request in requests {
        let method = request["method"].as_str().expect("method").to_string();
        let params_key = request
            .get("params")
            .cloned()
            .unwrap_or(json!({}))
            .to_string();
        if let Some(answer) = answers.get(&request["id"].to_string()) {
            by_method
                .entry(method)
                .or_default()
                .insert(params_key, answer.clone());
        }
    }
    for (method, outcomes) in by_method {
        if method == "session.hello"
            || outcomes
                .values()
                .all(|a| a["error"]["data"]["kind"] == "method_not_found")
        {
            continue;
        }
        let name: &'static str = Box::leak(method.into_boxed_str());
        table.register_raw(name, move |_, params| -> HandlerFuture {
            let answer = outcomes
                .get(&params.to_string())
                .cloned()
                .unwrap_or(json!({"result": {}}));
            Box::pin(async move {
                match answer.get("error") {
                    Some(error) => {
                        Err(serde_json::from_value(error.clone()).expect("error object"))
                    }
                    None => Ok(answer["result"].clone()),
                }
            })
        });
    }
    table
}

#[tokio::test]
async fn recorded_sessions_replay_exactly() {
    let all = sessions();
    assert!(all.len() >= 3);
    for (name, items) in all {
        let (answers, requests) = split(&items);
        let (server, _) = server(recorded_table(&answers, &requests));
        let mut client = Client::connect(&server, 1 << 20);
        let mut received = BTreeMap::new();
        for request in &requests {
            client.send(request.clone()).await;
            let response = client.receive().await;
            received.insert(response["id"].to_string(), response);
        }
        for (id, expected) in &answers {
            let actual = received
                .get(id)
                .unwrap_or_else(|| panic!("{name}: no answer to id {id}"));
            if expected["result"]["service"] == "lbd/0.1.0" {
                assert_eq!(
                    actual["result"]["version"], expected["result"]["version"],
                    "{name}: hello"
                );
                continue;
            }
            assert_eq!(actual, expected, "{name}: answer to id {id}");
        }
    }
}
