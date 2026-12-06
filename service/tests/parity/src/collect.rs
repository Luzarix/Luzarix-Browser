//! Collecting: the `script.evaluate` call of the collector script, and its answer flattened into named signals
//! (`navigator.hardwareConcurrency`, `screen.width`, …) that two collections can be compared by.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The collector script (marked so the fake engine can answer it).
pub const COLLECTOR: &str = include_str!("collector.js");
/// How long the collector may run (it measures frame rate and timers for about two seconds).
const TIME_LIMIT_MS: u32 = 20_000;

/// Signals by dotted name.
pub type Signals = BTreeMap<String, Value>;

/// The API call that collects the signals of `profile` (its active page, or `page`).
pub fn request(profile: &str, page: Option<&str>) -> (&'static str, Value) {
    let mut params = json!({
        "profile": profile,
        "expression": COLLECTOR,
        "world": "isolated",
        "await_promise": true,
        "timeout_ms": TIME_LIMIT_MS,
    });
    if let Some(page) = page {
        params["page"] = json!(page);
    }
    ("script.evaluate", params)
}

/// The signals of a `script.evaluate` result.
pub fn signals(result: &Value) -> Result<Signals, String> {
    if let Some(exception) = result.get("exception").and_then(Value::as_str) {
        return Err(format!("the collector threw: {exception}"));
    }
    let Some(object) = result["value"].as_object() else {
        return Err(format!(
            "the collector returned no object: {}",
            result["value"]
        ));
    };
    let mut flat = Signals::new();
    for (name, value) in object {
        flatten(name, value, &mut flat);
    }
    Ok(flat)
}

/// Objects become dotted names; arrays and plain values stay whole.
fn flatten(prefix: &str, value: &Value, out: &mut Signals) {
    match value {
        Value::Object(members) => {
            for (name, member) in members {
                flatten(&format!("{prefix}.{name}"), member, out);
            }
        }
        other => {
            out.insert(prefix.to_string(), other.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_signals_get_dotted_names() {
        let result =
            json!({"value": {"screen": {"width": 1920}, "fonts": ["Arial"], "timerDrift": 1.5}});
        let flat = signals(&result).expect("signals");
        assert_eq!(flat["screen.width"], 1920);
        assert_eq!(flat["fonts"], json!(["Arial"]));
        assert_eq!(flat.len(), 3);
    }

    #[test]
    fn a_failed_collector_is_an_error() {
        assert!(signals(&json!({"value": null, "exception": "TypeError"})).is_err());
        assert!(signals(&json!({"value": null})).is_err());
    }

    #[test]
    fn the_request_runs_in_an_isolated_world() {
        let (method, params) = request("Shop", Some("p2"));
        assert_eq!(method, "script.evaluate");
        assert_eq!(
            (params["world"].as_str(), params["page"].as_str()),
            (Some("isolated"), Some("p2"))
        );
        assert!(
            params["expression"]
                .as_str()
                .is_some_and(|e| e.contains("lb-parity collector"))
        );
    }
}
