//! Calls to an engine and its events, over the channel after `host.hello`.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use lb_api::{ErrorKind, ErrorObject};
use lb_calls::{Gone, Waiting};
use lb_rpc::Method;
use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncWrite, AsyncWriteExt, Lines};
use tokio::sync::mpsc;

use crate::CALL_TIMEOUT;

/// An event of the engine (`page.created`, `host.child_crashed`, …).
#[derive(Debug, Clone)]
pub struct EngineEvent {
    /// Event name.
    pub method: String,
    /// Payload.
    pub params: Value,
}

type Outcome = Result<Value, ErrorObject>;

/// The service's connection to one engine host. Clones share the connection.
#[derive(Debug, Clone)]
pub struct EngineLink {
    outgoing: mpsc::Sender<Vec<u8>>,
    waiting: Waiting<Outcome>,
    next_id: Arc<AtomicI64>,
}

fn unavailable<E>(_: E) -> ErrorObject {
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
        let waiting = Waiting::default();
        let unwritten = waiting.clone();
        tokio::spawn(async move {
            while let Some(line) = queue.recv().await {
                if writer.write_all(&line).await.is_err() {
                    unwritten.end();
                    break;
                }
            }
        });
        tokio::spawn(read_loop(
            lines,
            waiting.clone(),
            events_sender,
            outgoing.clone(),
        ));
        (
            EngineLink {
                outgoing,
                waiting,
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
        if self.waiting.ended() {
            return Err(unavailable(Gone));
        }
        self.outgoing.send(line).await.map_err(unavailable)
    }

    /// Calls a method by name with raw params (calls passed through from `lba/1`).
    pub async fn call_raw(&self, method: &str, params: Value) -> Result<Value, ErrorObject> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let call = self.waiting.add(id).map_err(unavailable)?;
        self.send_line(id, method, params).await?;
        match tokio::time::timeout(CALL_TIMEOUT, call.answer()).await {
            Ok(Ok(outcome)) => outcome,
            Ok(Err(gone)) => Err(unavailable(gone)),
            Err(_) => Err(ErrorObject::new(
                ErrorKind::Timeout,
                format!("the engine did not answer {method}"),
            )),
        }
    }
}

async fn read_loop<R: AsyncBufRead + Unpin>(
    mut lines: Lines<R>,
    waiting: Waiting<Outcome>,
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
            (None, Some(id)) => resolve(&waiting, id, &message),
            (None, None) => {}
        }
    }
    waiting.end();
}

fn resolve(waiting: &Waiting<Outcome>, id: &Value, message: &Value) {
    let Some(id) = id.as_i64() else { return };
    let outcome = match message.get("error") {
        Some(error) => Err(serde_json::from_value(error.clone()).unwrap_or_else(unavailable)),
        None => Ok(message.get("result").cloned().unwrap_or(Value::Null)),
    };
    waiting.answer(id, outcome);
}
