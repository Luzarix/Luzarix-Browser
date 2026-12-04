//! The start of a channel: `host.hello` (token and process id checked), our answer, `host.ready`.

use std::io;

use lb_control::host::HostHelloParams;
use lb_profile_schema::EngineVersion;
use lb_rpc::Request;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

use crate::link::{EngineEvent, EngineLink};

/// What the engine said about itself.
#[derive(Debug, Clone)]
pub struct HostHello {
    /// Engine version.
    pub engine_version: EngineVersion,
    /// Capabilities.
    pub capabilities: Vec<lb_control::host::Capability>,
    /// Process id it reported.
    pub pid: u32,
}

fn refused(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message.into())
}

/// Accepts an engine on a connected stream: the first message must be `host.hello` with `token` (and, when given,
/// the process id `pid`); then waits for `host.ready`.
pub async fn accept<S>(
    stream: S,
    token: &str,
    pid: Option<u32>,
) -> io::Result<(EngineLink, HostHello, mpsc::Receiver<EngineEvent>)>
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    let (reader, mut writer) = tokio::io::split(stream);
    let mut lines = BufReader::new(reader).lines();
    let first = lines
        .next_line()
        .await?
        .ok_or_else(|| refused("the engine closed the channel"))?;
    let request: Request =
        serde_json::from_str(&first).map_err(|_| refused("the first message is not a request"))?;
    let params: HostHelloParams = (request.method == "host.hello")
        .then(|| {
            request
                .params
                .clone()
                .and_then(|p| serde_json::from_value(p).ok())
        })
        .flatten()
        .ok_or_else(|| refused("the first message is not host.hello"))?;
    if params.token != token || pid.is_some_and(|expected| expected != params.pid) {
        return Err(refused("wrong token or process"));
    }
    let answer = json!({"jsonrpc": "2.0", "id": request.id, "result": {"version": "1.0"}});
    let mut line = serde_json::to_vec(&answer).unwrap_or_default();
    line.push(b'\n');
    writer.write_all(&line).await?;
    let ready = lines
        .next_line()
        .await?
        .ok_or_else(|| refused("the engine closed the channel"))?;
    let ready: Value = serde_json::from_str(&ready).unwrap_or_default();
    if ready["method"] != "host.ready" {
        return Err(refused("the engine did not send host.ready"));
    }
    let hello = HostHello {
        engine_version: params.engine_version,
        capabilities: params.capabilities,
        pid: params.pid,
    };
    let (link, events) = EngineLink::start(lines, writer);
    Ok((link, hello, events))
}
