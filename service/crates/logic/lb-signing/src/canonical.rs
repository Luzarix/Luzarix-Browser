//! Canonical JSON: UTF-8, object members sorted by name, no insignificant whitespace; strings escaped as
//! `serde_json` and Python's `json.dumps(ensure_ascii=False)` both do (short escapes for `\b \f \n \r \t`, `\u00XX`
//! for other control characters, everything else as is). Numbers are written as parsed (the formats use integers).

use serde_json::Value;

/// The canonical bytes of `value`.
pub fn canonical_bytes(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    write(value, &mut out);
    out
}

/// The bytes a signature covers: the document without its top-level `signature` member, canonical.
pub fn signed_bytes(document: &Value) -> Vec<u8> {
    match document.as_object() {
        Some(object) => {
            let mut body = object.clone();
            body.remove("signature");
            canonical_bytes(&Value::Object(body))
        }
        None => canonical_bytes(document),
    }
}

fn write(value: &Value, out: &mut Vec<u8>) {
    match value {
        Value::Object(object) => {
            let mut members: Vec<(&String, &Value)> = object.iter().collect();
            members.sort_by(|a, b| a.0.cmp(b.0));
            out.push(b'{');
            for (index, (name, member)) in members.into_iter().enumerate() {
                if index > 0 {
                    out.push(b',');
                }
                write_string(name, out);
                out.push(b':');
                write(member, out);
            }
            out.push(b'}');
        }
        Value::Array(items) => {
            out.push(b'[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(b',');
                }
                write(item, out);
            }
            out.push(b']');
        }
        Value::String(text) => write_string(text, out),
        other => out.extend_from_slice(other.to_string().as_bytes()),
    }
}

fn write_string(text: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(Value::String(text.to_owned()).to_string().as_bytes());
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn members_are_sorted_at_every_depth() {
        let value = json!({"b": 1, "a": {"d": [true, null], "c": "x"}});
        assert_eq!(
            canonical_bytes(&value),
            br#"{"a":{"c":"x","d":[true,null]},"b":1}"#
        );
    }

    #[test]
    fn strings_keep_unicode_and_escape_controls() {
        let value = json!({"name": "Профиль \"1\"\n\u{1}"});
        let text = String::from_utf8(canonical_bytes(&value)).expect("utf-8");
        assert_eq!(text, "{\"name\":\"Профиль \\\"1\\\"\\n\\u0001\"}");
    }
}
