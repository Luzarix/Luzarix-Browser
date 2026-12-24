//! `open_page`, `page_snapshot`, `screenshot`.

use serde_json::{Value, json};

use super::{args, definition, schema};
use crate::output::ToolOutput;
use crate::session::Session;

pub(crate) fn definitions() -> Vec<Value> {
    vec![
        definition(
            "open_page",
            "Opens a URL in a new tab of a running profile and waits for it to load.",
            schema(
                json!({"profile": {"type": "string", "description": "profile name or id"},
                       "url": {"type": "string", "description": "http or https address"}}),
                &["profile", "url"],
            ),
        ),
        definition(
            "page_snapshot",
            "The page as text: its title and address, then one line per actionable element with a `ref` \
             (like f0:n12), its role and name. Act on elements with their `ref`; take a new snapshot after the \
             page changed.",
            schema(
                json!({"profile": {"type": "string", "description": "profile name or id"},
                       "page": {"type": "string", "description": "page id such as p1; the active page by default"}}),
                &["profile"],
            ),
        ),
        definition(
            "screenshot",
            "A picture of the page as the browser shows it.",
            schema(
                json!({"profile": {"type": "string", "description": "profile name or id"},
                       "page": {"type": "string", "description": "page id such as p1; the active page by default"},
                       "full_page": {"type": "boolean", "description": "the whole page, not only the window"},
                       "marks": {"type": "boolean", "description": "boxes with the `ref`s of what can be clicked, in the window"}}),
                &["profile"],
            ),
        ),
    ]
}

pub(crate) async fn run(session: &Session, name: &str, arguments: &Value) -> Option<ToolOutput> {
    Some(match name {
        "open_page" => open(session, arguments).await,
        "page_snapshot" => snapshot(session, arguments).await,
        "screenshot" => screenshot(session, arguments).await,
        _ => return None,
    })
}

/// The params every page-level call starts with.
fn target(arguments: &Value) -> Result<Value, ToolOutput> {
    let mut params = json!({"profile": args::required(arguments, "profile")?});
    if let Some(page) = args::optional(arguments, "page") {
        params["page"] = json!(page);
    }
    Ok(params)
}

async fn open(session: &Session, arguments: &Value) -> ToolOutput {
    let (profile, url) = match (
        args::required(arguments, "profile"),
        args::required(arguments, "url"),
    ) {
        (Ok(profile), Ok(url)) => (profile, url),
        (Err(failure), _) | (_, Err(failure)) => return failure,
    };
    let params = json!({"profile": profile, "url": url, "wait": "load"});
    match session.call("pages.open", params).await {
        Ok(page) => ToolOutput::text(format!(
            "page {} \"{}\" {}",
            page["id"].as_str().unwrap_or("?"),
            page["title"].as_str().unwrap_or(""),
            page["url"].as_str().unwrap_or(url)
        )),
        Err(failure) => ToolOutput::failure(failure.0),
    }
}

async fn snapshot(session: &Session, arguments: &Value) -> ToolOutput {
    let mut params = match target(arguments) {
        Ok(params) => params,
        Err(failure) => return failure,
    };
    params["format"] = json!("text");
    match session.call("tracer.snapshot", params).await {
        Ok(result) => match result["text"].as_str() {
            Some(text) => ToolOutput::text(text),
            None => ToolOutput::failure("the service answered without the text form of the page"),
        },
        Err(failure) => ToolOutput::failure(failure.0),
    }
}

async fn screenshot(session: &Session, arguments: &Value) -> ToolOutput {
    let mut params = match target(arguments) {
        Ok(params) => params,
        Err(failure) => return failure,
    };
    let marks = args::flag(arguments, "marks");
    let whole = args::flag(arguments, "full_page");
    let taken = if marks {
        params["marks"] = json!(true);
        params["format"] = json!("text");
        let snapshot = session.call("tracer.snapshot", params).await;
        snapshot.map(|result| result["marks"].clone())
    } else {
        params["full_page"] = json!(whole);
        // A long page has to stay under the message limit.
        params["format"] = json!(if whole { "webp" } else { "png" });
        session.call("pages.screenshot", params).await
    };
    match taken {
        Ok(result) => match result["data"].as_str() {
            Some(data) => ToolOutput::image(
                data.to_string(),
                &format!("image/{}", result["format"].as_str().unwrap_or("png")),
                format!("{}x{} px", result["width"], result["height"]),
            ),
            None => ToolOutput::failure(
                "the screenshot did not come inline (it is larger than a message)",
            ),
        },
        Err(failure) => ToolOutput::failure(failure.0),
    }
}
