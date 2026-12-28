//! JSON Schema of `lba/1`, generated from the types and checked in as `docs/reference/api.schema.json`.
//!
//! The root describes every message; `x-lba-methods` maps each method to its params and result schemas and
//! `x-lba-events` maps each event to its payload schema.

use lb_rpc::catalog_table;
use schemars::generate::SchemaSettings;
use serde_json::{Value, json};

use crate::envelope::Message;
use crate::{API_VERSION, events, methods};

/// `$id` of the schema.
pub const SCHEMA_ID: &str = "urn:luzarix-browser:lba:1";

/// The schema as a JSON value.
pub fn api_schema() -> Value {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    let methods = catalog_table(&mut generator, methods::all());
    let events = catalog_table(&mut generator, events::EVENTS);
    let mut root = generator.into_root_schema_for::<Message>().to_value();
    if let Some(object) = root.as_object_mut() {
        object.insert("$id".into(), json!(SCHEMA_ID));
        object.insert(
            "title".into(),
            json!(format!("lba/1 {API_VERSION} message")),
        );
        object.insert("x-lba-version".into(), json!(API_VERSION));
        object.insert("x-lba-methods".into(), methods);
        object.insert("x-lba-events".into(), events);
    }
    root
}

/// The schema as checked in: pretty JSON with a final newline.
pub fn api_schema_text() -> String {
    let mut text = serde_json::to_string_pretty(&api_schema()).unwrap_or_default();
    text.push('\n');
    text
}
