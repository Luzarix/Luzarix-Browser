//! The manager as a client of `lbd`: one connection for calls, opened on first use (starting `lbd` when none runs)
//! and opened again when it ended; whole lists, bulk actions and the event stream build on it.

pub mod bulk;
pub mod events;
pub mod listing;
pub mod operations;

use std::sync::Arc;

use lb_api_client::{ApiClient, CallError};
use lb_rpc::Method;
use serde_json::Value;
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};

/// Name and version the manager gives in `session.hello`; the service records it as the creator of the profiles it
/// creates and as `by` in the events its calls cause.
pub const CLIENT: &str = concat!("luzarix-browser-manager/", env!("CARGO_PKG_VERSION"));

/// The connection for calls; clones share it.
#[derive(Debug, Clone, Default)]
pub struct ServiceLink {
    client: Arc<Mutex<Option<Arc<ApiClient>>>>,
}

impl ServiceLink {
    /// Calls method `M`. A connection that ended is replaced once (the service may have been restarted).
    pub async fn call<M: Method>(&self, params: &M::Params) -> AppResult<M::Result> {
        let client = self.client().await?;
        match client.call::<M>(params).await {
            Err(CallError::Io(_)) => {
                self.forget(&client).await;
                let client = self.client().await?;
                client.call::<M>(params).await.map_err(AppError::from)
            }
            other => other.map_err(AppError::from),
        }
    }

    /// The result of `session.hello` of the current connection.
    pub async fn hello(&self) -> AppResult<Value> {
        Ok(self.client().await?.hello.clone())
    }

    async fn client(&self) -> AppResult<Arc<ApiClient>> {
        let mut slot = self.client.lock().await;
        if let Some(client) = slot.as_ref() {
            return Ok(client.clone());
        }
        let client = lb_api_client::connect(CLIENT, &[], true)
            .await
            .map_err(|error| AppError::unreachable(&error))?;
        let client = Arc::new(client);
        *slot = Some(client.clone());
        Ok(client)
    }

    async fn forget(&self, stale: &Arc<ApiClient>) {
        let mut slot = self.client.lock().await;
        if slot
            .as_ref()
            .is_some_and(|client| Arc::ptr_eq(client, stale))
        {
            *slot = None;
        }
    }
}
