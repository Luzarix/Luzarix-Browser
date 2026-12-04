//! One client connection: a reader that handles requests concurrently and a writer task for answers and events.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use lb_api::session::HelloParams;
use lb_api::{ErrorKind, ErrorObject, Response};
use lb_rpc::{Id, Request};
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

use crate::dispatch::CallContext;
use crate::errors::error;
use crate::framing::{FrameError, encode, read_line};
use crate::server::Shared;
use crate::session::negotiate;

static CONNECTIONS: AtomicU64 = AtomicU64::new(1);

/// Serves one connection until the client closes it.
pub async fn serve<S: AsyncRead + AsyncWrite + Send + 'static>(stream: S, shared: Arc<Shared>) {
    let connection = CONNECTIONS.fetch_add(1, Ordering::Relaxed);
    shared.connections.fetch_add(1, Ordering::Relaxed);
    let (reader, mut writer) = tokio::io::split(stream);
    let (sender, mut outgoing) = mpsc::channel::<Vec<u8>>(crate::events::QUEUE);
    let writer_task = tokio::spawn(async move {
        while let Some(line) = outgoing.recv().await {
            if writer.write_all(&line).await.is_err() {
                break;
            }
        }
    });
    read_loop(BufReader::new(reader), connection, &sender, &shared).await;
    shared.events.unsubscribe(connection);
    shared.connections.fetch_sub(1, Ordering::Relaxed);
    drop(sender);
    let _ = writer_task.await;
}

async fn read_loop<R: AsyncRead + Unpin>(
    mut reader: BufReader<R>,
    connection: u64,
    sender: &mpsc::Sender<Vec<u8>>,
    shared: &Arc<Shared>,
) {
    let mut client: Option<String> = None;
    loop {
        let line = match read_line(&mut reader).await {
            Ok(Some(line)) => line,
            Ok(None) | Err(FrameError::Io(_)) => return,
            Err(FrameError::TooLong) => {
                let _ = sender
                    .send(failure(
                        None,
                        error(ErrorKind::ParseError, "message over 4 MiB"),
                    ))
                    .await;
                return;
            }
        };
        let request: Request = match serde_json::from_slice(&line) {
            Ok(request) => request,
            Err(problem) => {
                let kind = if serde_json::from_slice::<Value>(&line).is_ok() {
                    ErrorKind::InvalidRequest
                } else {
                    ErrorKind::ParseError
                };
                let _ = sender
                    .send(failure(
                        None,
                        error(kind, "not a request").with_detail(problem.to_string()),
                    ))
                    .await;
                continue;
            }
        };
        match &client {
            None => client = hello(request, connection, sender, shared).await,
            Some(name) => dispatch(
                request,
                name.clone(),
                connection,
                sender.clone(),
                shared.clone(),
            ),
        }
    }
}

async fn hello(
    request: Request,
    connection: u64,
    sender: &mpsc::Sender<Vec<u8>>,
    shared: &Arc<Shared>,
) -> Option<String> {
    if request.method != "session.hello" {
        let _ = sender
            .send(answer(
                &request,
                Err(error(
                    ErrorKind::InvalidRequest,
                    "the first request must be session.hello",
                )),
            ))
            .await;
        return None;
    }
    let params: HelloParams =
        match serde_json::from_value(request.params.clone().unwrap_or_default()) {
            Ok(params) => params,
            Err(problem) => {
                let _ = sender
                    .send(answer(
                        &request,
                        Err(crate::errors::invalid_params("session.hello", problem)),
                    ))
                    .await;
                return None;
            }
        };
    let outcome = negotiate(
        &params,
        &shared.service,
        shared.method_names(),
        shared.event_names(),
    );
    let accepted = outcome.is_ok();
    let _ = sender
        .send(answer(
            &request,
            outcome.map(|r| serde_json::to_value(r).unwrap_or_default()),
        ))
        .await;
    if !accepted {
        return None;
    }
    shared
        .events
        .subscribe(connection, params.events.clone(), sender.clone());
    Some(params.client.0)
}

fn dispatch(
    request: Request,
    client: String,
    connection: u64,
    sender: mpsc::Sender<Vec<u8>>,
    shared: Arc<Shared>,
) {
    tokio::spawn(async move {
        let cached = request
            .request_id
            .as_ref()
            .and_then(|id| shared.request_ids.get(&id.0));
        let outcome = match cached {
            Some(outcome) => outcome_from(outcome),
            None => {
                let context = CallContext {
                    client,
                    connection,
                    request_id: request.request_id.clone(),
                };
                let outcome = shared
                    .methods
                    .call(&request.method, context, request.params.clone())
                    .await;
                if let Some(id) = &request.request_id {
                    shared.request_ids.put(&id.0, outcome_value(&outcome));
                }
                outcome
            }
        };
        let _ = sender.send(answer(&request, outcome)).await;
    });
}

fn outcome_value(outcome: &Result<Value, ErrorObject>) -> Value {
    match outcome {
        Ok(result) => serde_json::json!({ "result": result }),
        Err(problem) => serde_json::json!({ "error": problem }),
    }
}

fn outcome_from(stored: Value) -> Result<Value, ErrorObject> {
    match (stored.get("result"), stored.get("error")) {
        (Some(result), _) => Ok(result.clone()),
        (_, Some(problem)) => Err(serde_json::from_value(problem.clone())
            .unwrap_or_else(|_| crate::errors::internal("cache"))),
        _ => Err(crate::errors::internal("cache")),
    }
}

fn answer(request: &Request, outcome: Result<Value, ErrorObject>) -> Vec<u8> {
    let response = match outcome {
        Ok(result) => Response::success(request, result),
        Err(problem) => Response::failure(
            Some(request.id.clone()),
            request.request_id.clone(),
            problem,
        ),
    };
    encode(&response)
}

fn failure(id: Option<Id>, problem: ErrorObject) -> Vec<u8> {
    encode(&Response::failure(id, None, problem))
}
