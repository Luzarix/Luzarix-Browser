//! JSON Schemas of the file formats, checked in as `docs/reference/transfer.schema.json` and
//! `docs/reference/engines.schema.json`.

use schemars::generate::SchemaSettings;
use serde_json::{Value, json};

use crate::engine_manifest::{EngineChannelIndex, EngineManifest};
use crate::file_map::FileMap;
use crate::template::FingerprintTemplate;
use crate::transfer_manifest::TransferManifest;

/// `$id` of the transfer schema.
pub const TRANSFER_SCHEMA_ID: &str = "urn:luzarix-browser:lbx:1";

/// `$id` of the engine manifest schema.
pub const ENGINES_SCHEMA_ID: &str = "urn:luzarix-browser:lbe:1";

/// Transfer manifest (root), file map and fingerprint template (`$defs`).
pub fn transfer_schema() -> Value {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    generator.subschema_for::<FileMap>();
    generator.subschema_for::<FingerprintTemplate>();
    let root = generator
        .into_root_schema_for::<TransferManifest>()
        .to_value();
    titled(
        root,
        TRANSFER_SCHEMA_ID,
        "lbx/1 — Luzarix Browser transfer manifest",
    )
}

/// Engine release manifest (root) and the channel list (`$defs`).
pub fn engines_schema() -> Value {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    generator.subschema_for::<EngineChannelIndex>();
    let root = generator
        .into_root_schema_for::<EngineManifest>()
        .to_value();
    titled(
        root,
        ENGINES_SCHEMA_ID,
        "lbe/1 — Luzarix Browser engine release manifest",
    )
}

fn titled(mut root: Value, id: &str, title: &str) -> Value {
    if let Some(object) = root.as_object_mut() {
        object.insert("$id".into(), json!(id));
        object.insert("title".into(), json!(title));
    }
    root
}

/// A schema as checked in: pretty JSON with a final newline.
pub fn schema_text(schema: &Value) -> String {
    let mut text = serde_json::to_string_pretty(schema).unwrap_or_default();
    text.push('\n');
    text
}
