//! The wire of MCP: JSON-RPC 2.0, the stdio transport (one message per line, no embedded line breaks).

use serde_json::{Value, json};

/// The protocol revisions this server speaks, newest first; a client asking for another gets the newest.
pub(crate) const PROTOCOLS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

pub(crate) const PARSE_ERROR: i64 = -32700;
pub(crate) const INVALID_REQUEST: i64 = -32600;
pub(crate) const METHOD_NOT_FOUND: i64 = -32601;
pub(crate) const INVALID_PARAMS: i64 = -32602;

/// A successful response.
pub(crate) fn result(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

/// An error response.
pub(crate) fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The protocol revision answered to `initialize`: the client's own when supported, else the newest.
pub(crate) fn negotiate(requested: Option<&str>) -> &'static str {
    PROTOCOLS
        .iter()
        .copied()
        .find(|revision| Some(*revision) == requested)
        .unwrap_or(PROTOCOLS[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_supported_revision_is_kept_and_another_gets_the_newest() {
        assert_eq!(negotiate(Some("2024-11-05")), "2024-11-05");
        assert_eq!(negotiate(Some("1999-01-01")), PROTOCOLS[0]);
        assert_eq!(negotiate(None), PROTOCOLS[0]);
    }

    #[test]
    fn responses_carry_the_request_id() {
        assert_eq!(result(&json!(7), json!({}))["id"], 7);
        assert_eq!(
            error(&json!("a"), METHOD_NOT_FOUND, "no")["error"]["code"],
            -32601
        );
    }
}
