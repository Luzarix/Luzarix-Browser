//! `click` and `type_text`: actions on an element by the `ref` of a snapshot. They go through native input, so the
//! page sees a user.

use serde_json::{Value, json};

use super::{args, definition, schema};
use crate::output::ToolOutput;
use crate::session::Session;

pub(crate) fn definitions() -> Vec<Value> {
    let common = json!({"profile": {"type": "string", "description": "profile name or id"},
                        "ref": {"type": "string", "description": "the element's ref from page_snapshot, like f0:n12"},
                        "page": {"type": "string", "description": "page id such as p1; the active page by default"}});
    let mut typing = common.clone();
    typing["text"] = json!({"type": "string", "description": "the text to type"});
    typing["clear"] = json!({"type": "boolean", "description": "clear the field first"});
    vec![
        definition(
            "click",
            "Clicks an element: scrolls it into view, moves the pointer to it and clicks like a person would.",
            schema(common, &["profile", "ref"]),
        ),
        definition(
            "type_text",
            "Types text into an element (a field, a text area); clicks it first to focus it.",
            schema(typing, &["profile", "ref", "text"]),
        ),
    ]
}

pub(crate) async fn run(session: &Session, name: &str, arguments: &Value) -> Option<ToolOutput> {
    Some(match name {
        "click" => click(session, arguments).await,
        "type_text" => type_text(session, arguments).await,
        _ => return None,
    })
}

/// The params both tools start with: profile, page and the element named by its `ref`.
fn element(arguments: &Value) -> Result<Value, ToolOutput> {
    let (profile, node) = (
        args::required(arguments, "profile")?,
        args::required(arguments, "ref")?,
    );
    let mut params = json!({"profile": profile, "element": {"ref": node}});
    if let Some(page) = args::optional(arguments, "page") {
        params["page"] = json!(page);
    }
    Ok(params)
}

async fn click(session: &Session, arguments: &Value) -> ToolOutput {
    let params = match element(arguments) {
        Ok(params) => params,
        Err(failure) => return failure,
    };
    match session.call("element.click", params).await {
        Ok(_) => ToolOutput::text(format!(
            "clicked {}",
            arguments["ref"].as_str().unwrap_or("?")
        )),
        Err(failure) => ToolOutput::failure(failure.0),
    }
}

async fn type_text(session: &Session, arguments: &Value) -> ToolOutput {
    let mut params = match element(arguments) {
        Ok(params) => params,
        Err(failure) => return failure,
    };
    let Some(text) = arguments.get("text").and_then(Value::as_str) else {
        return ToolOutput::failure("the argument `text` is required (a string)");
    };
    params["text"] = json!(text);
    params["clear"] = json!(args::flag(arguments, "clear"));
    match session.call("element.type", params).await {
        Ok(_) => ToolOutput::text(format!(
            "typed {} character(s) into {}",
            text.chars().count(),
            arguments["ref"].as_str().unwrap_or("?")
        )),
        Err(failure) => ToolOutput::failure(failure.0),
    }
}
