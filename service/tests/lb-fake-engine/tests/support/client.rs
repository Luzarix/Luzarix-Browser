//! An in-memory client of the server for tests.

#![allow(dead_code, unreachable_pub)]

use std::sync::Arc;
use std::time::Duration;

use lb_server::{EventHub, MethodTable, Server};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, ReadHalf, WriteHalf};

/// A client connected to a server through an in-memory stream.
pub struct Client {
    reader: BufReader<ReadHalf<DuplexStream>>,
    writer: WriteHalf<DuplexStream>,
}

/// A server with `table` and its event hub.
pub fn server(table: MethodTable) -> (Server, Arc<EventHub>) {
    let events = Arc::new(EventHub::default());
    (Server::new("lbd/0.1.0", table, events.clone()), events)
}

impl Client {
    /// Connects with a buffer of `capacity` bytes between client and server.
    pub fn connect(server: &Server, capacity: usize) -> Client {
        let (near, far) = tokio::io::duplex(capacity);
        let server = server.clone();
        tokio::spawn(async move { server.serve_stream(far).await });
        let (reader, writer) = tokio::io::split(near);
        Client {
            reader: BufReader::new(reader),
            writer,
        }
    }

    /// Sends one message.
    pub async fn send(&mut self, message: Value) {
        let mut line = serde_json::to_vec(&message).expect("json");
        line.push(b'\n');
        self.writer.write_all(&line).await.expect("send");
    }

    /// Receives one message (fails the test after 30 s: a loaded computer or a CI runner is slow).
    pub async fn receive(&mut self) -> Value {
        self.receive_within(Duration::from_secs(30)).await
    }

    /// Receives one message (fails the test after `limit`).
    pub async fn receive_within(&mut self, limit: Duration) -> Value {
        self.try_receive_within(limit)
            .await
            .unwrap_or_else(|| panic!("a message within {limit:?}"))
    }

    /// Receives one message, or `None` when none comes within `limit`.
    pub async fn try_receive_within(&mut self, limit: Duration) -> Option<Value> {
        let mut line = String::new();
        tokio::time::timeout(limit, self.reader.read_line(&mut line))
            .await
            .ok()?
            .expect("read");
        Some(serde_json::from_str(&line).expect("json line"))
    }

    /// Sends `session.hello` listing `events` and returns the result.
    pub async fn hello(&mut self, events: &[&str]) -> Value {
        self.send(json!({"jsonrpc": "2.0", "id": 0, "method": "session.hello",
            "params": {"client": "test/1.0", "versions": ["1.0"], "events": events}}))
            .await;
        self.receive().await
    }

    /// Calls a method and returns the response.
    pub async fn call(&mut self, id: u64, method: &str, params: Value) -> Value {
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await;
        self.receive().await
    }
}
