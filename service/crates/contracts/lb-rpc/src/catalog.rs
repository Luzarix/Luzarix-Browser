//! Method and event tables and the schema tables generated from them.

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::{Map, Value, json};

use crate::method::{Event, Method};

/// Produces the schema of a type with a shared generator (definitions land in `$defs`).
pub type SchemaFn = fn(&mut SchemaGenerator) -> Schema;

/// One row of a method or event table.
#[derive(Debug, Clone, Copy)]
pub struct CatalogEntry {
    /// Wire name.
    pub name: &'static str,
    /// Schema of the params (of the payload for an event).
    pub params: SchemaFn,
    /// Schema of the result; `None` for an event.
    pub result: Option<SchemaFn>,
}

fn schema_of<T: JsonSchema>(generator: &mut SchemaGenerator) -> Schema {
    generator.subschema_for::<T>()
}

impl CatalogEntry {
    /// The row of method `M`.
    pub const fn method<M: Method>() -> Self {
        Self {
            name: M::NAME,
            params: schema_of::<M::Params>,
            result: Some(schema_of::<M::Result>),
        }
    }

    /// The row of event `E`.
    pub const fn event<E: Event>() -> Self {
        Self {
            name: E::NAME,
            params: schema_of::<E>,
            result: None,
        }
    }
}

/// `{name: {params, result}}` for a method table, `{name: {params}}` for an event table, in table order.
pub fn catalog_table<'a>(
    generator: &mut SchemaGenerator,
    entries: impl IntoIterator<Item = &'a CatalogEntry>,
) -> Value {
    let mut rows = Map::new();
    for entry in entries {
        let mut row = Map::new();
        row.insert("params".into(), (entry.params)(generator).to_value());
        if let Some(result) = entry.result {
            row.insert("result".into(), result(generator).to_value());
        }
        rows.insert(entry.name.into(), Value::Object(row));
    }
    json!(rows)
}
