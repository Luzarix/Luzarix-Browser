//! A connected client: typed calls answered by id, events in a queue.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use lb_api::ErrorObject;
use lb_rpc::Method;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot};

/// Why a call failed.
#[derive(Debug)]
pub enum CallError {
    /// The service answered with an error.
    Api(ErrorObject),
    /// The connection failed or closed.
    Io(std::io::Error),
}

impl std::fmt::Display for CallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Api(error) => write!(f, "{} ({:?})", error.message, error.data.kind),
            Self::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for CallError {}

type Pending = Arc<Mutex<HashMap<i64, oneshot::Sender<Value>>>>;

/// A client of `lba/1`.
#[derive(Debug)]
pub struct ApiClient {
    outgoing: mpsc::Sender<Vec<u8>>,
    pending: Pending,
    next_id: AtomicI64,
    /// Events the client listed in `session.hello` (`method`, `params`).
    pub events: mpsc::Receiver<(String, Value)>,
    /// The result of `session.hello`.
    pub hello: Value,
}

fn line(message: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(message).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

impl ApiClient {
    /// Starts a session on a connected stream.
    pub async fn hello<S>(stream: S, client: &str, events: &[&str]) -> std::io::Result<ApiClient>
    where
        S: AsyncRead + AsyncWrite + Send + 'static,
    {
        let (reader, mut writer) = tokio::io::split(stream);
        let (outgoing, mut queue) = mpsc::channel::<Vec<u8>>(256);
        tokio::spawn(async move {
            while let Some(bytes) = queue.recv().await {
                if writer.write_all(&bytes).await.is_err() {
                    break;
                }
            }
        });
        let pending: Pending = Arc::default();
        let (event_sender, event_queue) = mpsc::channel(4096);
        tokio::spawn(read_loop(
            BufReader::new(reader),
            pending.clone(),
            event_sender,
        ));
        let mut api = ApiClient {
            outgoing,
            pending,
            next_id: AtomicI64::new(1),
            events: event_queue,
            hello: Value::Null,
        };
        let params = json!({"client": client, "versions": ["1.0"], "events": events});
        api.hello = api
            .raw("session.hello", params)
            .await
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        Ok(api)
    }

    /// Takes the event queue out, for an owner that shares the client between tasks and reads events in one.
    pub fn take_events(&mut self) -> mpsc::Receiver<(String, Value)> {
        std::mem::replace(&mut self.events, mpsc::channel(1).1)
    }

    /// Calls method `M`.
    pub async fn call<M: Method>(&self, params: &M::Params) -> Result<M::Result, CallError> {
        let value =
            serde_json::to_value(params).map_err(|e| CallError::Io(std::io::Error::other(e)))?;
        let result = self.raw(M::NAME, value).await?;
        serde_json::from_value(result).map_err(|e| CallError::Io(std::io::Error::other(e)))
    }

    /// Calls a method by name.
    pub async fn raw(&self, method: &str, params: Value) -> Result<Value, CallError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = oneshot::channel();
        if let Ok(mut pending) = self.pending.lock() {
            pending.insert(id, sender);
        }
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let closed = || {
            CallError::Io(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "the service closed the connection",
            ))
        };
        self.outgoing
            .send(line(&request))
            .await
            .map_err(|_| closed())?;
        let answer = receiver.await.map_err(|_| closed())?;
        match answer.get("error") {
            Some(error) => Err(CallError::Api(
                serde_json::from_value(error.clone())
                    .map_err(|e| CallError::Io(std::io::Error::other(e)))?,
            )),
            None => Ok(answer.get("result").cloned().unwrap_or(Value::Null)),
        }
    }
}

async fn read_loop<R: AsyncRead + Unpin>(
    reader: BufReader<R>,
    pending: Pending,
    events: mpsc::Sender<(String, Value)>,
) {
    let mut lines = reader.lines();
    while let Ok(Some(text)) = lines.next_line().await {
        let Ok(message) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if let Some(method) = message.get("method").and_then(Value::as_str) {
            let _ = events.try_send((method.to_string(), message["params"].clone()));
            continue;
        }
        let Some(id) = message.get("id").and_then(Value::as_i64) else {
            continue;
        };
        if let Some(sender) = pending.lock().ok().and_then(|mut p| p.remove(&id)) {
            let _ = sender.send(message);
        }
    }
    if let Ok(mut pending) = pending.lock() {
        pending.clear();
    }
}
