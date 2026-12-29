//! Calls checked against `docs/reference/api.schema.json`.

use jsonschema::Validator;
use serde_json::{Value, json};

use super::Client;

/// A validator of `schema`, a part of the API schema `root`.
pub fn validator(root: &Value, schema: &Value) -> Validator {
    let mut document = json!({ "$schema": root["$schema"], "$defs": root["$defs"] });
    document
        .as_object_mut()
        .expect("object")
        .extend(schema.as_object().expect("schema").clone());
    jsonschema::validator_for(&document).expect("compiles")
}

/// Calls `method`, checks the answer against the schema, and returns it.
pub async fn checked(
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
