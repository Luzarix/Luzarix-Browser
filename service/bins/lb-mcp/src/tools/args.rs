//! Reading a tool's arguments: a missing or mistyped one is reported to the model as the tool's failure.

use serde_json::Value;

use crate::output::ToolOutput;

/// A required string argument.
pub(crate) fn required<'a>(arguments: &'a Value, name: &str) -> Result<&'a str, ToolOutput> {
    arguments
        .get(name)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| {
            ToolOutput::failure(format!(
                "the argument `{name}` is required (a non-empty string)"
            ))
        })
}

/// An optional string argument.
pub(crate) fn optional<'a>(arguments: &'a Value, name: &str) -> Option<&'a str> {
    arguments
        .get(name)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

/// An optional whole number argument within `low ..= high`; outside it the default is used.
pub(crate) fn number(arguments: &Value, name: &str, default: u64, low: u64, high: u64) -> u64 {
    arguments
        .get(name)
        .and_then(Value::as_u64)
        .filter(|value| (low..=high).contains(value))
        .unwrap_or(default)
}

/// An optional boolean argument.
pub(crate) fn flag(arguments: &Value, name: &str) -> bool {
    arguments
        .get(name)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn missing_and_empty_strings_are_reported() {
        let arguments = json!({"profile": "Shop", "empty": ""});
        assert_eq!(required(&arguments, "profile").ok(), Some("Shop"));
        assert!(required(&arguments, "empty").is_err());
        assert!(
            required(&arguments, "absent")
                .expect_err("missing")
                .is_error
        );
        assert_eq!(optional(&arguments, "empty"), None);
    }

    #[test]
    fn numbers_outside_the_range_use_the_default() {
        let arguments = json!({"wait": 500, "small": 0});
        assert_eq!(number(&arguments, "wait", 60, 1, 300), 60);
        assert_eq!(number(&arguments, "small", 60, 1, 300), 60);
        assert_eq!(number(&json!({"wait": 20}), "wait", 60, 1, 300), 20);
    }
}
