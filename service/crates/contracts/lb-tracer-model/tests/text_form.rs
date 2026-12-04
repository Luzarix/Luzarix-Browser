//! Rules of the compact text form.

use lb_tracer_model::text_form::{MAX_TEXT, format, quoted};
use lb_tracer_model::{PageModel, Query};
use serde_json::json;

fn model(nodes: serde_json::Value, frames: serde_json::Value) -> PageModel {
    serde_json::from_value(json!({
        "schema": "lbt/1", "url": "https://a.example/", "title": "A", "revision": 1,
        "viewport": { "width": 800, "height": 600, "dpr": 1 },
        "scroll": { "x": 0, "y": 0, "width": 800, "height": 600 },
        "frames": frames, "nodes": nodes
    }))
    .expect("a page model")
}

#[test]
fn only_actionable_nodes_get_a_line() {
    let page = model(
        json!([
            { "ref": "f0:n1", "role": "heading", "name": "Title" },
            { "ref": "f0:n2", "role": "button", "name": "Go", "actions": ["click"] }
        ]),
        json!([{ "index": 0, "url": "https://a.example/", "origin": "https://a.example" }]),
    );
    assert_eq!(
        format(&page),
        "page \"A\" https://a.example/ rev 1\nf0:n2 button \"Go\"\n"
    );
}

#[test]
fn frames_without_actionable_nodes_are_left_out() {
    let page = model(
        json!([{ "ref": "f1:n1", "role": "text", "text": "hello" }]),
        json!([
            { "index": 0, "url": "https://a.example/", "origin": "https://a.example" },
            { "index": 1, "parent": 0, "url": "https://b.example/", "origin": "https://b.example", "cross_origin": true }
        ]),
    );
    assert_eq!(format(&page), "page \"A\" https://a.example/ rev 1\n");
}

#[test]
fn quoting_escapes_flattens_and_cuts() {
    assert_eq!(quoted("say \"hi\"\n\tnow"), "\"say \\\"hi\\\" now\"");
    assert_eq!(quoted("a\\b"), "\"a\\\\b\"");
    let long = "x".repeat(MAX_TEXT + 5);
    let cut = quoted(&long);
    assert!(cut.ends_with("…\""));
    assert_eq!(cut.chars().count(), MAX_TEXT + 3);
}

#[test]
fn the_same_model_gives_the_same_text() {
    let page = model(
        json!([{ "ref": "f0:n9", "role": "checkbox", "name": "A", "actions": ["click"],
                 "state": { "checked": "mixed", "disabled": true, "required": true } }]),
        json!([{ "index": 0, "url": "https://a.example/", "origin": "https://a.example" }]),
    );
    let first = format(&page);
    assert_eq!(first, format(&page.clone()));
    assert!(first.ends_with("f0:n9 checkbox \"A\" mixed disabled required\n"));
}

#[test]
fn queries_are_tagged_objects() {
    let query: Query =
        serde_json::from_value(json!({ "role": { "role": "button", "name": "Sign in" } }))
            .expect("a role query");
    assert!(matches!(query, Query::Role(ref role) if role.name.as_deref() == Some("Sign in")));
    assert!(serde_json::from_value::<Query>(json!({ "css": "a", "xpath": "//a" })).is_err());
    assert!(serde_json::from_value::<Query>(json!("css:a")).is_err());
}
