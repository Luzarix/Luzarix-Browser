//! Format checks of stored files. Version 1 files need no migration; a file of a newer format is refused with a
//! clear message instead of being misread.

use serde_json::Value;

use crate::error::{StoreError, StoreResult};

/// Format tags this service reads.
const KNOWN: [&str; 2] = ["lbp/1", "lbp-state/1"];

/// Checks the `schema` tag of a stored profile or state document.
pub fn check_format(document: &Value, what: &str) -> StoreResult<()> {
    match document.get("schema").and_then(Value::as_str) {
        Some(tag) if KNOWN.contains(&tag) => Ok(()),
        Some(tag) => Err(StoreError::Format(format!(
            "{what}: format {tag} (update Luzarix Browser)"
        ))),
        None => Err(StoreError::Format(format!("{what}: no format tag"))),
    }
}
