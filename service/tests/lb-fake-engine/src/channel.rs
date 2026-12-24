//! The `lbc/1` conversation on a stream: `host.hello`, `host.ready`, then answers to the service.

use std::time::Duration;

use lb_control::host::{Capability, HostHelloParams};
use lb_profile_schema::EngineVersion;
use lb_rpc::{Id, JsonRpcVersion, Request};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};

use crate::dispatch::call;
use crate::state::Engine;

/// How long a context with a page that closes slowly takes.
const SLOW_CLOSE: Duration = Duration::from_secs(120);

async fn write_line<W: AsyncWrite + Unpin>(writer: &mut W, message: &Value) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(message).unwrap_or_default();
    line.push(b'\n');
    writer.write_all(&line).await
}

fn hello(token: &str) -> Value {
    let params = HostHelloParams {
        token: token.to_string(),
        engine_version: EngineVersion(crate::FAKE_VERSION.into()),
        versions: vec![lb_api::session::ApiVersion("1.0".into())],
        capabilities: vec![
            Capability::OffscreenWindow,
            Capability::RingFrames,
            Capability::Tracer,
            Capability::InputSchedule,
            Capability::Cdp,
            Capability::Extensions,
        ],
        pid: std::process::id(),
    };
    json!({"jsonrpc": "2.0", "id": 1, "method": "host.hello", "params": params})
}

/// Speaks `lbc/1` on `stream` until the service closes it or asks for shutdown.
pub async fn run<S: AsyncRead + AsyncWrite + Unpin>(stream: S, token: &str) -> std::io::Result<()> {
    let (reader, mut writer) = tokio::io::split(stream);
    let mut lines = BufReader::new(reader).lines();
    write_line(&mut writer, &hello(token)).await?;
    let Some(answer) = lines.next_line().await? else {
        return Ok(());
    };
    let answer: Value = serde_json::from_str(&answer).unwrap_or_default();
    if answer.get("result").is_none() {
        return Err(std::io::Error::other(format!(
            "host.hello refused: {answer}"
        )));
    }
    write_line(
        &mut writer,
        &json!({"jsonrpc": "2.0", "method": "host.ready", "params": {}}),
    )
    .await?;
    let mut engine = Engine::default();
    while let Some(line) = lines.next_line().await? {
        let Ok(request) = serde_json::from_str::<Request>(&line) else {
            continue;
        };
        if request.method == "contexts.close" && engine.closes_slowly() {
            tokio::time::sleep(SLOW_CLOSE).await;
        }
        let outcome = call(
            &mut engine,
            &request.method,
            request.params.clone().unwrap_or(json!({})),
        );
        for (method, params) in outcome.events {
            write_line(
                &mut writer,
                &json!({"jsonrpc": "2.0", "method": method, "params": params}),
            )
            .await?;
        }
        write_line(&mut writer, &response(&request.id, outcome.result)).await?;
        if engine.shutting_down {
            break;
        }
    }
    Ok(())
}

fn response(id: &Id, result: Result<Value, lb_api::ErrorObject>) -> Value {
    let mut message = json!({"jsonrpc": JsonRpcVersion::Spec20, "id": id});
    match result {
        Ok(value) => message["result"] = value,
        Err(problem) => message["error"] = serde_json::to_value(problem).unwrap_or_default(),
    }
    message
}
