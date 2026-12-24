//! Which calls a network client is refused: every method whose params can hold a path on the service's computer has
//! a rule, local addresses are recognised however they are written, the rest passes.

use std::collections::BTreeSet;

use lb_api::local_only::{DETAIL, always, refusal};
use lb_api::{ErrorKind, api_schema};
use serde_json::{Value, json};

/// Methods whose params can hold a path; the settings are compared by the service itself.
fn methods_with_paths() -> Vec<String> {
    let schema = api_schema();
    let table = schema["x-lba-methods"].as_object().expect("methods");
    let has_path = |row: &Value| reaches(&schema, &row["params"], "FilePath", &mut BTreeSet::new());
    table
        .iter()
        .filter(|(name, row)| has_path(row) && *name != "service.settings.set")
        .map(|(name, _)| name.clone())
        .collect()
}

/// Whether `node` refers to the definition `wanted`, directly or through other definitions.
fn reaches(schema: &Value, node: &Value, wanted: &str, seen: &mut BTreeSet<String>) -> bool {
    match node {
        Value::Object(members) => members.iter().any(|(key, value)| {
            let Some(name) = value.as_str().filter(|_| key == "$ref") else {
                return reaches(schema, value, wanted, seen);
            };
            let name = name.rsplit('/').next().unwrap_or_default();
            name == wanted
                || (seen.insert(name.to_string())
                    && reaches(schema, &schema["$defs"][name], wanted, seen))
        }),
        Value::Array(items) => items.iter().any(|item| reaches(schema, item, wanted, seen)),
        _ => false,
    }
}

/// Params with a path at every place where a method takes one.
fn with_paths() -> Value {
    json!({"to": {"file": "C:\\out"}, "path": "C:\\in", "dev_path": "C:\\engine", "files": ["C:\\a"]})
}

#[test]
fn no_method_takes_a_path_from_the_network() {
    let methods = methods_with_paths();
    assert!(methods.len() >= 13, "found only {methods:?}");
    for method in methods {
        let refused = refusal(&method, &with_paths(), true)
            .unwrap_or_else(|| panic!("{method} takes a path from the network"));
        assert_eq!(refused.data.kind, ErrorKind::NotSupported, "{method}");
        assert_eq!(refused.data.detail.as_deref(), Some(DETAIL), "{method}");
    }
}

#[test]
fn the_same_methods_without_a_path_pass() {
    let passes = |method: &str, params: Value| refusal(method, &params, false).is_none();
    assert!(passes("pages.screenshot", json!({"profile": "Shop"})));
    assert!(passes(
        "pages.pdf",
        json!({"profile": "Shop", "to": "inline"})
    ));
    assert!(passes("input.drag", json!({"files": []})));
    assert!(passes("engines.install", json!({"version": "159.0.0.0"})));
    assert!(passes("engines.install", json!({"dev_path": null})));
    assert!(passes(
        "extensions.install",
        json!({"profile": "Shop", "package": "a package of the library"})
    ));
    assert!(passes("profiles.start", json!({"profile": "Shop"})));
    assert!(!always("pages.screenshot"));
    assert!(always("frames.open") && always("service.remote_access.token"));
}

#[test]
fn cdp_is_not_switched_on_from_the_network() {
    let with = |on: bool| json!({"profile": "Shop", "automation": {"cdp": on}});
    assert!(always("automation.cdp.enable"));
    for method in ["profiles.create", "profiles.update"] {
        assert!(refusal(method, &with(true), true).is_some(), "{method}");
        assert!(refusal(method, &with(false), true).is_none(), "{method}");
    }
}

#[test]
fn a_stream_is_for_clients_on_the_same_computer() {
    let to_websocket = json!({"profile": "Shop", "to": "websocket"});
    assert!(refusal("stream.start", &to_websocket, true).is_none());
    assert!(refusal("stream.start", &to_websocket, false).is_some());
    let to_file = json!({"to": {"file": "C:\\out.h264"}});
    assert!(refusal("stream.start", &to_file, true).is_some());
}

#[test]
fn only_web_addresses_are_opened_for_the_network() {
    for url in [
        "https://example.com/",
        "HTTP://example.com",
        "data:text/html,hi",
        "about:blank",
        "example.com",
    ] {
        let params = json!({"url": url});
        assert!(refusal("pages.open", &params, true).is_none(), "{url}");
    }
    for url in [
        "file:///C:/Users",
        " FILE:///etc/passwd",
        "fi\tle:///etc/passwd",
        "\u{1}file:///etc/passwd",
        "view-source:file:///etc/passwd",
        "C:\\Users\\me\\notes.txt",
        "chrome://settings",
        "about:settings",
        "javascript:alert(1)",
    ] {
        let params = json!({"url": url});
        assert!(refusal("pages.open", &params, true).is_some(), "{url:?}");
        assert!(
            refusal("pages.navigate", &params, true).is_some(),
            "{url:?}"
        );
        let start = json!({"start": {"urls": ["https://example.com/", url]}});
        assert!(
            refusal("profiles.create", &start, true).is_some(),
            "{url:?}"
        );
        assert!(
            refusal("profiles.update", &start, true).is_some(),
            "{url:?}"
        );
    }
}
