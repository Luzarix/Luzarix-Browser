//! `docs/reference/tracer.schema.json` is generated from the types; every example in `docs/reference/examples/tracer-*.json` validates
//! against it, parses and survives a round trip; the text form of every page example equals its checked-in
//! `tracer-*.txt` (snapshot).
//!
//! Regenerate the schema and the snapshots: set `LB_WRITE_SCHEMAS=1` and run
//! `cargo test -p lb-tracer-model --test schema`.

use std::path::PathBuf;

use lb_tracer_model::{ModelDiff, PageModel, text_form, tracer_schema, tracer_schema_text};
use serde_json::{Value, json};

fn examples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/reference/examples")
}

fn writing() -> bool {
    std::env::var_os("LB_WRITE_SCHEMAS").is_some()
}

fn checked_in(path: &PathBuf, generated: &str) -> String {
    if writing() {
        std::fs::write(path, generated).expect("write the checked-in file");
    }
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .replace("\r\n", "\n")
}

#[test]
fn checked_in_schema_matches_the_types() {
    let generated = tracer_schema_text();
    let path = examples().join("../tracer.schema.json");
    assert!(
        checked_in(&path, &generated) == generated,
        "docs/reference/tracer.schema.json is out of date: run `LB_WRITE_SCHEMAS=1 cargo test -p lb-tracer-model --test schema`"
    );
}

fn tracer_examples() -> Vec<(String, Value)> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(examples()).expect("docs/reference/examples") {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .to_string();
        if name.starts_with("tracer-") && name.ends_with(".json") {
            let text = std::fs::read_to_string(&path).expect("readable");
            all.push((name, serde_json::from_str(&text).expect("JSON")));
        }
    }
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

fn round_trip<T>(json: &Value, name: &str)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let first: T = serde_json::from_value(json.clone()).expect("parses");
    let written = serde_json::to_value(&first).expect("serialises");
    let second: T = serde_json::from_value(written).expect("parses again");
    assert_eq!(first, second, "{name}: round trip");
}

#[test]
fn examples_validate_parse_and_round_trip() {
    let root = tracer_schema();
    let all = tracer_examples();
    assert!(all.len() >= 3, "expected page and diff examples");
    for (name, json) in all {
        let schema = if name.starts_with("tracer-diff-") {
            json!({ "$schema": root["$schema"], "$defs": root["$defs"], "$ref": "#/$defs/ModelDiff" })
        } else {
            root.clone()
        };
        let validator = jsonschema::options()
            .build(&schema)
            .expect("schema compiles");
        let errors: Vec<String> = validator
            .iter_errors(&json)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{name}: {errors:#?}");
        if name.starts_with("tracer-diff-") {
            round_trip::<ModelDiff>(&json, &name);
        } else {
            round_trip::<PageModel>(&json, &name);
        }
    }
}

#[test]
fn text_forms_match_the_snapshots() {
    for (name, json) in tracer_examples() {
        if name.starts_with("tracer-diff-") {
            continue;
        }
        let model: PageModel = serde_json::from_value(json).expect("parses");
        let generated = text_form::format(&model);
        let path = examples().join(name.replace(".json", ".txt"));
        assert_eq!(
            checked_in(&path, &generated),
            generated,
            "{name}: text form changed"
        );
    }
}
