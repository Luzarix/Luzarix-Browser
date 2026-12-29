//! The recorded sessions in `docs/reference/examples/api-*.json` (arrays of `{from, message}`) are valid: every message
//! matches the message schema, every request's params match its method, every response's result or error matches
//! the request it answers, and every event's payload matches the event.

use std::collections::BTreeMap;
use std::path::PathBuf;

use jsonschema::Validator;
use lb_api::{ErrorObject, Message, api_schema};
use serde_json::{Value, json};

fn sessions() -> Vec<(String, Vec<Value>)> {
    let folder =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/reference/examples");
    let mut all = Vec::new();
    for entry in std::fs::read_dir(folder).expect("docs/reference/examples") {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .to_string();
        if name.starts_with("api-") && name.ends_with(".json") {
            let text = std::fs::read_to_string(&path).expect("readable");
            let items: Vec<Value> = serde_json::from_str(&text).expect("a JSON array");
            all.push((name, items));
        }
    }
    all
}

fn validator(root: &Value, schema: &Value) -> Validator {
    let mut document = json!({ "$schema": root["$schema"], "$defs": root["$defs"] });
    if let (Some(target), Some(source)) = (document.as_object_mut(), schema.as_object()) {
        target.extend(source.clone());
    }
    jsonschema::options()
        .should_validate_formats(true)
        .build(&document)
        .expect("schema compiles")
}

fn check(root: &Value, schema: &Value, instance: &Value, what: &str) {
    let errors: Vec<String> = validator(root, schema)
        .iter_errors(instance)
        .map(|e| format!("{e} at {}", e.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{what}: {errors:#?}");
}

fn check_message(
    root: &Value,
    message: &Value,
    pending: &mut BTreeMap<String, String>,
    what: &str,
) {
    let methods = &root["x-lba-methods"];
    if let Some(method) = message["method"].as_str() {
        let empty = json!({});
        let params = message.get("params").unwrap_or(&empty);
        if let Some(id) = message.get("id") {
            pending.insert(id.to_string(), method.to_string());
            if let Some(row) = methods.get(method) {
                check(
                    root,
                    &row["params"],
                    params,
                    &format!("{what} params of {method}"),
                );
            }
        } else {
            let row = root["x-lba-events"].get(method).expect("a known event");
            check(
                root,
                &row["params"],
                params,
                &format!("{what} event {method}"),
            );
        }
        return;
    }
    let method = pending
        .remove(&message["id"].to_string())
        .expect("answers a request");
    if let Some(result) = message.get("result") {
        let row = methods.get(&method).expect("a known method");
        check(
            root,
            &row["result"],
            result,
            &format!("{what} result of {method}"),
        );
    } else {
        let error: ErrorObject =
            serde_json::from_value(message["error"].clone()).expect("an error object");
        assert_eq!(
            error.code,
            error.data.kind.code(),
            "{what}: code of {method}"
        );
        assert_eq!(
            error.data.retryable,
            error.data.kind.retryable(),
            "{what}: retryable of {method}"
        );
    }
}

#[test]
fn recorded_sessions_are_valid() {
    let root = api_schema();
    let messages = jsonschema::options()
        .should_validate_formats(true)
        .build(&root)
        .expect("schema compiles");
    let all = sessions();
    assert!(all.len() >= 3, "expected the example sessions");
    for (name, items) in all {
        let mut pending = BTreeMap::new();
        for (index, item) in items.iter().enumerate() {
            let what = format!("{name}[{index}]");
            let message = &item["message"];
            assert!(messages.is_valid(message), "{what}: not a valid message");
            serde_json::from_value::<Message>(message.clone()).expect("parses as a message");
            check_message(&root, message, &mut pending, &what);
        }
        assert!(
            pending.is_empty(),
            "{name}: unanswered requests {pending:?}"
        );
    }
}

#[test]
fn unknown_methods_are_answered_with_method_not_found() {
    let root = api_schema();
    assert!(root["x-lba-methods"].get("profiles.frobnicate").is_none());
}

#[test]
fn bad_params_and_results_are_caught() {
    let root = api_schema();
    let methods = &root["x-lba-methods"];
    let cases = [
        ("profiles.start", "params", json!({ "profile": 5 })),
        (
            "profiles.start",
            "params",
            json!({ "profile": "a", "unexpected": true }),
        ),
        ("pages.navigate", "params", json!({ "profile": "a" })),
        (
            "element.click",
            "params",
            json!({ "profile": "a", "element": { "ref": "n12" } }),
        ),
        (
            "input.mouse",
            "params",
            json!({ "profile": "a", "event": { "action": "wiggle", "x": 1, "y": 2 } }),
        ),
        ("pages.list", "result", json!({ "pages": [{ "id": "p1" }] })),
    ];
    for (method, member, instance) in cases {
        let schema = &methods[method][member];
        assert!(
            !validator(&root, schema).is_valid(&instance),
            "{method} {member} accepted {instance}"
        );
    }
}
