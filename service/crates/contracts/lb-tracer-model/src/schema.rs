//! JSON Schema of `lbt/1`, generated from the types and checked in as `docs/reference/tracer.schema.json`.
//!
//! The root describes a page model; `$defs` also holds `ModelDiff` and `Query`.

use schemars::generate::SchemaSettings;
use serde_json::{Value, json};

use crate::diff::ModelDiff;
use crate::page::PageModel;
use crate::query::Query;

/// `$id` of the schema.
pub const SCHEMA_ID: &str = "urn:luzarix-browser:lbt:1";

/// The schema as a JSON value.
pub fn tracer_schema() -> Value {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    generator.subschema_for::<ModelDiff>();
    generator.subschema_for::<Query>();
    let mut root = generator.into_root_schema_for::<PageModel>().to_value();
    if let Some(object) = root.as_object_mut() {
        object.insert("$id".into(), json!(SCHEMA_ID));
        object.insert("title".into(), json!("lbt/1 — Luzarix Browser page model"));
    }
    root
}

/// The schema as checked in: pretty JSON with a final newline.
pub fn tracer_schema_text() -> String {
    let mut text = serde_json::to_string_pretty(&tracer_schema()).unwrap_or_default();
    text.push('\n');
    text
}
