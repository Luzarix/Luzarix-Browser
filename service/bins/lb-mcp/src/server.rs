//! The server loop: reads JSON-RPC lines from the client, answers `initialize`, `ping`, `tools/list` and `tools/call`;
//! requests run concurrently (a profile that takes a minute to start must not hold up a `ping`).

use std::io;
use std::sync::Arc;

use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::mpsc;
use tokio::task::JoinSet;

use crate::protocol;
use crate::session::Session;
use crate::tools;

const INSTRUCTIONS: &str = "Tools for Luzarix Browser profiles: list_profiles, start_profile, stop_profile, \
open_page, page_snapshot (the page as text with `ref`s), click and type_text by `ref`, screenshot. Take a snapshot \
before acting on a page and again after the page changed.";

/// Serves one client until its input ends; replies still being prepared are sent first.
pub(crate) async fn serve<R, W>(reader: R, mut writer: W, session: Session) -> io::Result<()>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin + Send + 'static,
{
    let session = Arc::new(session);
    let (replies, mut outbox) = mpsc::unbounded_channel::<Value>();
    let writing = tokio::spawn(async move {
        while let Some(reply) = outbox.recv().await {
            let mut line = reply.to_string().into_bytes();
            line.push(b'\n');
            if writer.write_all(&line).await.is_err() || writer.flush().await.is_err() {
                break;
            }
        }
    });
    let mut running = JoinSet::new();
    let mut lines = reader.lines();
    while let Some(line) = lines.next_line().await? {
        if line.trim().is_empty() {
            continue;
        }
        let (session, replies) = (session.clone(), replies.clone());
        running.spawn(async move {
            if let Some(reply) = handle(&session, &line).await {
                let _ = replies.send(reply);
            }
        });
    }
    while running.join_next().await.is_some() {}
    drop(replies);
    let _ = writing.await;
    Ok(())
}

/// The reply to one line; none for a notification.
pub(crate) async fn handle(session: &Session, line: &str) -> Option<Value> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return Some(protocol::error(
            &Value::Null,
            protocol::PARSE_ERROR,
            "not valid JSON",
        ));
    };
    let id = message.get("id").cloned();
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        // A response to a request this server never sends, or junk.
        return id.map(|id| protocol::error(&id, protocol::INVALID_REQUEST, "not a request"));
    };
    let id = id?;
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => protocol::result(&id, initialize(&params)),
        "ping" => protocol::result(&id, json!({})),
        "tools/list" => protocol::result(&id, json!({"tools": tools::definitions()})),
        "tools/call" => call_tool(session, &id, &params).await,
        other => protocol::error(
            &id,
            protocol::METHOD_NOT_FOUND,
            &format!("no method {other}"),
        ),
    })
}

fn initialize(params: &Value) -> Value {
    let requested = params.get("protocolVersion").and_then(Value::as_str);
    json!({
        "protocolVersion": protocol::negotiate(requested),
        "capabilities": {"tools": {"listChanged": false}},
        "serverInfo": {"name": "lb-mcp", "version": env!("CARGO_PKG_VERSION")},
        "instructions": INSTRUCTIONS,
    })
}

async fn call_tool(session: &Session, id: &Value, params: &Value) -> Value {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return protocol::error(id, protocol::INVALID_PARAMS, "tools/call needs a tool name");
    };
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    match tools::call(session, name, &arguments).await {
        Some(output) => protocol::result(id, output.to_json()),
        None => protocol::error(id, protocol::INVALID_PARAMS, &format!("no tool {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Session {
        Session::new("lb-mcp-tests/1".into(), false)
    }

    async fn reply(line: &str) -> Value {
        handle(&session(), line).await.expect("a reply")
    }

    #[tokio::test]
    async fn initialize_names_the_server_and_keeps_a_supported_revision() {
        let answer = reply(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#).await;
        assert_eq!(answer["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(answer["result"]["serverInfo"]["name"], "lb-mcp");
        assert!(answer["result"]["capabilities"]["tools"].is_object());
    }

    #[tokio::test]
    async fn the_tool_list_has_the_documented_tools_with_schemas() {
        let answer = reply(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).await;
        let tools = answer["result"]["tools"].as_array().expect("tools");
        let names: Vec<&str> = tools
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .collect();
        assert_eq!(
            names,
            [
                "list_profiles",
                "start_profile",
                "stop_profile",
                "create_profile",
                "change_exit",
                "open_page",
                "page_snapshot",
                "screenshot",
                "click",
                "type_text"
            ]
        );
        assert!(
            tools
                .iter()
                .all(|tool| tool["inputSchema"]["type"] == "object"
                    && tool["description"].is_string())
        );
    }

    #[tokio::test]
    async fn notifications_get_no_answer_and_bad_input_gets_an_error() {
        assert!(
            handle(
                &session(),
                r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
            )
            .await
            .is_none()
        );
        assert_eq!(
            reply("{not json").await["error"]["code"],
            protocol::PARSE_ERROR
        );
        assert_eq!(
            reply(r#"{"jsonrpc":"2.0","id":3,"method":"nothing"}"#).await["error"]["code"],
            protocol::METHOD_NOT_FOUND
        );
        assert_eq!(
            reply(r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"nothing"}}"#)
                .await["error"]["code"],
            protocol::INVALID_PARAMS
        );
        assert_eq!(
            reply(r#"{"jsonrpc":"2.0","id":5,"method":"ping"}"#).await["result"],
            json!({})
        );
    }

    #[tokio::test]
    async fn a_tool_with_a_missing_argument_fails_as_a_result_the_model_can_read() {
        let answer = reply(r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"click","arguments":{}}}"#).await;
        assert_eq!(answer["result"]["isError"], true);
        assert!(
            answer["result"]["content"][0]["text"]
                .as_str()
                .unwrap_or("")
                .contains("`profile` is required")
        );
    }

    #[tokio::test]
    async fn the_loop_answers_every_line_and_ends_with_its_input() {
        let input = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\n";
        let (client, server) = tokio::io::duplex(8192);
        let (read_side, mut write_side) = tokio::io::split(client);
        let serving = tokio::spawn(serve(
            tokio::io::BufReader::new(&input[..]),
            server,
            session(),
        ));
        let mut lines = tokio::io::BufReader::new(read_side).lines();
        let mut ids = Vec::new();
        while let Ok(Some(line)) = lines.next_line().await {
            ids.push(
                serde_json::from_str::<Value>(&line).expect("json")["id"]
                    .as_i64()
                    .expect("id"),
            );
        }
        ids.sort_unstable();
        assert_eq!(ids, [1, 2]);
        serving.await.expect("task").expect("served");
        let _ = write_side.shutdown().await;
    }
}
