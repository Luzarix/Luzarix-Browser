//! The server over a real endpoint of the platform layer.

#![cfg(windows)]

use std::sync::Arc;
use std::time::Duration;

use lb_platform::pipe::{PipeServer, connect};
use lb_server::{EventHub, MethodTable, Server};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[tokio::test]
async fn hello_over_a_named_pipe() {
    let name = format!(r"\\.\pipe\lb-server-test-{}", std::process::id());
    let server = Server::new(
        "lbd/0.1.0",
        MethodTable::new(),
        Arc::new(EventHub::default()),
    );
    let endpoint = PipeServer::bind(&name).expect("bind");
    tokio::spawn(async move { server.run(endpoint).await });
    let stream = connect(&name, Duration::from_secs(5))
        .await
        .expect("connect");
    let (reader, mut writer) = tokio::io::split(stream);
    let hello = json!({"jsonrpc": "2.0", "id": 1, "method": "session.hello",
        "params": {"client": "pipe-test/1.0", "versions": ["1.0"], "events": []}});
    let mut line = serde_json::to_vec(&hello).expect("json");
    line.push(b'\n');
    writer.write_all(&line).await.expect("send");
    let mut answer = String::new();
    BufReader::new(reader)
        .read_line(&mut answer)
        .await
        .expect("receive");
    let answer: Value = serde_json::from_str(&answer).expect("json");
    assert_eq!(answer["result"]["client"], "pipe-test/1.0");
    assert_eq!(answer["result"]["service"], "lbd/0.1.0");
}
