//! JSON Schema of `lbp/1`, generated from the types and checked in as `docs/reference/profile.schema.json`.
//!
//! The root describes `profile.json`; `$defs` also holds `ProfileState` (`state.json`), `ValidationReport` and
//! `Rule` (the validator's rule format).

use schemars::generate::SchemaSettings;
use serde_json::{Value, json};

use crate::profile::Profile;
use crate::state::ProfileState;
use crate::validation::{Rule, ValidationReport};

/// `$id` of the schema.
pub const SCHEMA_ID: &str = "urn:luzarix-browser:lbp:1";

/// The schema as a JSON value.
pub fn profile_schema() -> Value {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    generator.subschema_for::<ProfileState>();
    generator.subschema_for::<ValidationReport>();
    generator.subschema_for::<Rule>();
    let mut root = generator.into_root_schema_for::<Profile>().to_value();
    if let Some(object) = root.as_object_mut() {
        object.insert("$id".into(), json!(SCHEMA_ID));
        object.insert("title".into(), json!("lbp/1 — Luzarix Browser profile"));
    }
    root
}

/// The schema as checked in: pretty JSON with a final newline.
pub fn profile_schema_text() -> String {
    let mut text = serde_json::to_string_pretty(&profile_schema()).unwrap_or_default();
    text.push('\n');
    text
}
