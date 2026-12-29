//! The tools: one module per group, each with `definitions()` (what `tools/list` shows) and `run(name, ..)`.
//! A tool never talks to the browser itself: it builds the params of one or two API calls and shapes the answer for a
//! model — short text, `ref`s to act on, errors with their kind.

mod args;
mod connection;
mod elements;
mod pages;
mod profiles;

use serde_json::Value;

use crate::output::ToolOutput;
use crate::session::Session;

/// Every tool, for `tools/list`.
pub(crate) fn definitions() -> Vec<Value> {
    [
        profiles::definitions(),
        connection::definitions(),
        pages::definitions(),
        elements::definitions(),
    ]
    .concat()
}

/// Runs the tool `name`; `None` when there is none of that name.
pub(crate) async fn call(session: &Session, name: &str, arguments: &Value) -> Option<ToolOutput> {
    if let Some(output) = profiles::run(session, name, arguments).await {
        return Some(output);
    }
    if let Some(output) = connection::run(session, name, arguments).await {
        return Some(output);
    }
    if let Some(output) = pages::run(session, name, arguments).await {
        return Some(output);
    }
    elements::run(session, name, arguments).await
}

/// The JSON Schema of a tool's arguments: object members, which of them are required.
pub(crate) fn schema(properties: Value, required: &[&str]) -> Value {
    serde_json::json!({"type": "object", "properties": properties, "required": required,
        "additionalProperties": false})
}

/// A tool entry of `tools/list`.
pub(crate) fn definition(name: &str, description: &str, input_schema: Value) -> Value {
    serde_json::json!({"name": name, "description": description, "inputSchema": input_schema})
}
