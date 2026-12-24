//! Texts of an extension in its default language: `__MSG_name__` in the manifest stands for a message of
//! `_locales/<default_locale>/messages.json`.

use std::path::Path;

use serde_json::{Map, Value};

/// The messages of the default language; empty without one.
pub(crate) fn of(folder: &Path, manifest: &Map<String, Value>) -> Map<String, Value> {
    let locale = manifest.get("default_locale").and_then(Value::as_str);
    let Some(locale) = locale.filter(|l| l.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
    else {
        return Map::new();
    };
    let path = folder.join("_locales").join(locale).join("messages.json");
    let bytes = std::fs::read(path).unwrap_or_default();
    match serde_json::from_str(&crate::manifest::plain_json(&bytes)) {
        Ok(Value::Object(messages)) => messages,
        _ => Map::new(),
    }
}

/// `text` with its `__MSG_name__` parts replaced (the names are case-insensitive); unknown ones stay.
pub(crate) fn resolve(text: &str, messages: &Map<String, Value>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, tail)) = rest.split_once("__MSG_") {
        out.push_str(before);
        let Some((name, after)) = tail.split_once("__") else {
            out.push_str("__MSG_");
            rest = tail;
            continue;
        };
        match message(messages, name) {
            Some(found) => out.push_str(found),
            None => out.push_str(&format!("__MSG_{name}__")),
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

fn message<'a>(messages: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    messages
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .and_then(|(_, value)| value.get("message"))
        .and_then(Value::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn messages_replace_their_names() {
        let messages = json!({"appName": {"message": "Notes"}});
        let messages = messages.as_object().expect("an object");
        assert_eq!(resolve("__MSG_APPNAME__ 2", messages), "Notes 2");
        assert_eq!(resolve("__MSG_other__", messages), "__MSG_other__");
        assert_eq!(resolve("plain __MSG_", messages), "plain __MSG_");
    }
}
