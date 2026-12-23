//! The connection: typed calls, from any task.

use std::sync::Arc;

use lb_api_client::{ApiClient, CallError};
use lb_rpc::Method;
use serde_json::Value;

use crate::events::Events;

/// A session with the service; clones share it. What it opened (frame deliveries) ends when the last clone is dropped.
#[derive(Debug, Clone)]
pub struct Browser {
    client: Arc<ApiClient>,
}

impl Browser {
    /// Calls method `M` (a marker type of [`crate::api::methods`]).
    pub async fn call<M: Method>(&self, params: &M::Params) -> Result<M::Result, CallError> {
        self.client.call::<M>(params).await
    }

    /// Calls a method by name, for one a newer service has.
    pub async fn raw(&self, method: &str, params: Value) -> Result<Value, CallError> {
        self.client.raw(method, params).await
    }

    /// The answer of `session.hello`: the service's version and the protocol version of the session.
    pub fn hello(&self) -> &Value {
        &self.client.hello
    }
}

async fn session(
    name: &str,
    events: &[&str],
    start_service: bool,
) -> std::io::Result<(Browser, Events)> {
    let mut client = lb_api_client::connect(name, events, start_service).await?;
    let events = Events::new(client.take_events());
    let client = Arc::new(client);
    Ok((Browser { client }, events))
}

/// Connects as `name` (`program/version`) and listens to `events` (exact names or groups such as `page.*`). With no
/// service running, starts `lbd` — the file [`crate::LBD_VARIABLE`] names, else `lbd` next to the running program.
pub async fn connect(name: &str, events: &[&str]) -> std::io::Result<(Browser, Events)> {
    session(name, events, true).await
}

/// As [`connect`], but fails when no service is running.
pub async fn connect_running(name: &str, events: &[&str]) -> std::io::Result<(Browser, Events)> {
    session(name, events, false).await
}
