//! The connection to the service, made on the first tool call and made again when it broke (the service may end after
//! a quiet period).

use std::sync::Arc;

use lb_api_client::{ApiClient, CallError};
use serde_json::Value;
use tokio::sync::Mutex;

/// A failed call, as the tools report it.
#[derive(Debug)]
pub(crate) struct CallFailure(pub(crate) String);

/// The connection of one `lb-mcp` process.
pub(crate) struct Session {
    client_name: String,
    start_service: bool,
    api: Mutex<Option<Arc<ApiClient>>>,
}

impl Session {
    pub(crate) fn new(client_name: String, start_service: bool) -> Session {
        Session {
            client_name,
            start_service,
            api: Mutex::new(None),
        }
    }

    async fn connected(&self) -> Result<Arc<ApiClient>, CallFailure> {
        let mut slot = self.api.lock().await;
        if let Some(api) = slot.as_ref() {
            return Ok(api.clone());
        }
        let api = lb_api_client::connect(&self.client_name, &[], self.start_service)
            .await
            .map_err(|problem| {
                CallFailure(format!(
                    "cannot reach the Luzarix Browser service: {problem}"
                ))
            })?;
        let api = Arc::new(api);
        *slot = Some(api.clone());
        Ok(api)
    }

    async fn forget(&self) {
        *self.api.lock().await = None;
    }

    /// Calls an API method; a broken connection is made again once.
    pub(crate) async fn call(&self, method: &str, params: Value) -> Result<Value, CallFailure> {
        for attempt in 0..2 {
            let api = self.connected().await?;
            match api.raw(method, params.clone()).await {
                Ok(result) => return Ok(result),
                Err(CallError::Api(error)) => return Err(CallFailure(describe(&error))),
                Err(CallError::Io(problem)) if attempt == 1 => {
                    return Err(CallFailure(format!(
                        "the service connection failed: {problem}"
                    )));
                }
                Err(CallError::Io(_)) => self.forget().await,
            }
        }
        Err(CallFailure("the service connection failed".into()))
    }
}

/// `kind: message (detail)` of an error object: the kind is what an assistant can act on.
fn describe(error: &lb_api::ErrorObject) -> String {
    let kind = serde_json::to_value(error.data.kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default();
    match &error.data.detail {
        Some(detail) => format!("{kind}: {} ({detail})", error.message),
        None => format!("{kind}: {}", error.message),
    }
}
