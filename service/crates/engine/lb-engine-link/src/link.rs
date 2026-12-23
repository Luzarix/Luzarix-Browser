//! Calls to an engine and its events, over the channel after `host.hello`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use lb_api::{ErrorKind, ErrorObject};
use lb_rpc::Method;
use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncWrite, AsyncWriteExt, Lines};
use tokio::sync::{mpsc, oneshot};

use crate::CALL_TIMEOUT;

/// An event of the engine (`page.created`, `host.child_crashed`, …).
#[derive(Debug, Clone)]
pub struct EngineEvent {
    /// Event name.
    pub method: String,
    /// Payload.
    pub params: Value,
}

type Pending = Arc<Mutex<HashMap<i64, oneshot::Sender<Result<Value, ErrorObject>>>>>;

/// The service's connection to one engine host. Clones share the connection.
#[derive(Debug, Clone)]
pub struct EngineLink {
    outgoing: mpsc::Sender<Vec<u8>>,
    pending: Pending,
    next_id: Arc<AtomicI64>,
}

fn unavailable() -> ErrorObject {
    ErrorObject::new(ErrorKind::EngineUnavailable, "the engine host is gone")
}

impl EngineLink {
    pub(crate) fn start<R, W>(
        lines: Lines<R>,
        mut writer: W,
    ) -> (EngineLink, mpsc::Receiver<EngineEvent>)
    where
        R: AsyncBufRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        let (outgoing, mut queue) = mpsc::channel::<Vec<u8>>(256);
        let (events_sender, events) = mpsc::channel(1024);
        let pending: Pending = Arc::default();
        tokio::spawn(async move {
            while let Some(line) = queue.recv().await {
                if writer.write_all(&line).await.is_err() {
                    break;
                }
            }
        });
        tokio::spawn(read_loop(
            lines,
            pending.clone(),
            events_sender,
            outgoing.clone(),
        ));
        (
            EngineLink {
                outgoing,
                pending,
                next_id: Arc::new(AtomicI64::new(100)),
            },
            events,
        )
    }

    /// Calls method `M` of the engine.
    pub async fn call<M: Method>(&self, params: &M::Params) -> Result<M::Result, ErrorObject> {
        let value = serde_json::to_value(params)
            .map_err(|e| ErrorObject::new(ErrorKind::InternalError, e.to_string()))?;
        let result = self.call_raw(M::NAME, value).await?;
        serde_json::from_value(result)
            .map_err(|e| ErrorObject::new(ErrorKind::InternalError, format!("engine answer: {e}")))
    }

    /// Sends a call without waiting for its answer: calls of one task reach the engine in their order.
    pub async fn post<M: Method>(&self, params: &M::Params) -> Result<(), ErrorObject> {
        let value = serde_json::to_value(params)
            .map_err(|e| ErrorObject::new(ErrorKind::InternalError, e.to_string()))?;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.send_line(id, M::NAME, value).await
    }

    async fn send_line(&self, id: i64, method: &str, params: Value) -> Result<(), ErrorObject> {
        let mut line = serde_json::to_vec(
            &json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}),
        )
        .unwrap_or_default();
        line.push(b'\n');
        self.outgoing.send(line).await.map_err(|_| unavailable())
    }

    /// Calls a method by name with raw params (calls passed through from `lba/1`).
    pub async fn call_raw(&self, method: &str, params: Value) -> Result<Value, ErrorObject> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = oneshot::channel();
        if let Ok(mut pending) = self.pending.lock() {
            pending.insert(id, sender);
        }
        self.send_line(id, method, params).await?;
        match tokio::time::timeout(CALL_TIMEOUT, receiver).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(unavailable()),
            Err(_) => Err(ErrorObject::new(
                ErrorKind::Timeout,
                format!("the engine did not answer {method}"),
            )),
        }
    }

    /// Whether the channel is closed.
    pub fn is_closed(&self) -> bool {
        self.outgoing.is_closed()
    }
}

async fn read_loop<R: AsyncBufRead + Unpin>(
    mut lines: Lines<R>,
    pending: Pending,
    events: mpsc::Sender<EngineEvent>,
    outgoing: mpsc::Sender<Vec<u8>>,
) {
    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match (
            message.get("method").and_then(Value::as_str),
            message.get("id"),
        ) {
            (Some(method), Some(id)) => {
                let answer = json!({"jsonrpc": "2.0", "id": id, "error": ErrorObject::new(ErrorKind::MethodNotFound, format!("no method {method}"))});
                let mut bytes = serde_json::to_vec(&answer).unwrap_or_default();
                bytes.push(b'\n');
                let _ = outgoing.send(bytes).await;
            }
            (Some(method), None) => {
                let _ = events
                    .send(EngineEvent {
                        method: method.to_string(),
                        params: message["params"].clone(),
                    })
                    .await;
            }
            (None, Some(id)) => resolve(&pending, id, &message),
            (None, None) => {}
        }
    }
    if let Ok(mut pending) = pending.lock() {
        for (_, sender) in pending.drain() {
            let _ = sender.send(Err(unavailable()));
        }
    }
}

fn resolve(pending: &Pending, id: &Value, message: &Value) {
    let Some(id) = id.as_i64() else { return };
    let Some(sender) = pending.lock().ok().and_then(|mut p| p.remove(&id)) else {
        return;
    };
    let outcome = match message.get("error") {
        Some(error) => Err(serde_json::from_value(error.clone()).unwrap_or_else(|_| unavailable())),
        None => Ok(message.get("result").cloned().unwrap_or(Value::Null)),
    };
    let _ = sender.send(outcome);
}
