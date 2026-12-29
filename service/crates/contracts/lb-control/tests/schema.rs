//! `docs/reference/control.schema.json` is generated from the types and must stay in sync with them; the recorded
//! channel sessions in `docs/reference/examples/control-*.json` are valid message by message, in both directions.
//!
//! Regenerate: set `LB_WRITE_SCHEMAS=1` and run `cargo test -p lb-control --test schema`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use jsonschema::Validator;
use lb_control::route::DataKey;
use lb_control::{control_schema, control_schema_text};
use serde_json::{Value, json};

fn docs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/reference")
}

#[test]
fn checked_in_schema_matches_the_types() {
    let generated = control_schema_text();
    let path = docs().join("control.schema.json");
    if std::env::var_os("LB_WRITE_SCHEMAS").is_some() {
        std::fs::write(&path, &generated).expect("write docs/reference/control.schema.json");
    }
    let checked_in = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        checked_in == generated,
        "docs/reference/control.schema.json is out of date: run `LB_WRITE_SCHEMAS=1 cargo test -p lb-control --test schema`"
    );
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

fn table_of(sender: &str) -> &'static str {
    if sender == "service" {
        "x-lbc-methods"
    } else {
        "x-lbc-engine-methods"
    }
}

fn sessions() -> Vec<(String, Vec<Value>)> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(docs().join("examples")).expect("docs/reference/examples") {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .to_string();
        if name.starts_with("control-") && name.ends_with(".json") {
            let text = std::fs::read_to_string(&path).expect("readable");
            all.push((name, serde_json::from_str(&text).expect("a JSON array")));
        }
    }
    all
}

/// Requests waiting for an answer: (sender, id) -> (table, method).
type Pending<'a> = BTreeMap<(String, String), (&'static str, &'a str)>;

fn check_call<'a>(
    root: &Value,
    sender: &str,
    message: &'a Value,
    pending: &mut Pending<'a>,
    what: &str,
) {
    let method = message["method"].as_str().expect("method");
    let empty = json!({});
    let params = message.get("params").unwrap_or(&empty);
    let row = match message.get("id") {
        Some(id) => {
            pending.insert(
                (sender.to_string(), id.to_string()),
                (table_of(sender), method),
            );
            root[table_of(sender)].get(method)
        }
        None => root["x-lbc-events"].get(method),
    };
    check(
        root,
        &row.expect("a known method or event")["params"],
        params,
        what,
    );
}

fn check_answer(
    root: &Value,
    sender: &str,
    message: &Value,
    pending: &mut Pending<'_>,
    what: &str,
) {
    let caller = if sender == "engine" {
        "service"
    } else {
        "engine"
    };
    let key = (caller.to_string(), message["id"].to_string());
    let (table, method) = pending.remove(&key).expect("answers a request");
    check(
        root,
        &root[table][method]["result"],
        &message["result"],
        what,
    );
}

#[test]
fn recorded_sessions_are_valid() {
    let root = control_schema();
    let all = sessions();
    assert!(all.len() >= 3, "expected the control sessions");
    for (name, items) in &all {
        let mut pending = Pending::new();
        for (index, item) in items.iter().enumerate() {
            let (sender, message) = (item["from"].as_str().expect("from"), &item["message"]);
            let what = format!("{name}[{index}]");
            if message.get("method").is_some() {
                check_call(&root, sender, message, &mut pending, &what);
            } else {
                check_answer(&root, sender, message, &mut pending, &what);
            }
        }
        assert!(pending.is_empty(), "{name}: unanswered requests");
    }
}

#[test]
fn the_engine_serves_the_page_level_groups_of_the_api() {
    let root = control_schema();
    let methods = root["x-lbc-methods"].as_object().expect("methods");
    for name in [
        "pages.navigate",
        "input.schedule",
        "tracer.snapshot",
        "element.locate",
        "frames.open",
    ] {
        assert!(methods.contains_key(name), "{name}");
    }
    for name in [
        "profiles.start",
        "element.click",
        "proxies.add",
        "service.shutdown",
        "transfer.identity",
    ] {
        assert!(
            !methods.contains_key(name),
            "{name} belongs to the service only"
        );
    }
}

#[test]
fn the_data_key_never_appears_in_debug_output() {
    let key = DataKey([0x5a; 32]);
    assert_eq!(format!("{key:?}"), "DataKey(..)");
    let text = serde_json::to_string(&key).expect("serialises");
    let back: DataKey = serde_json::from_str(&text).expect("parses");
    assert_eq!(back, key);
    assert!(serde_json::from_str::<DataKey>("\"c2hvcnQ=\"").is_err());
}
