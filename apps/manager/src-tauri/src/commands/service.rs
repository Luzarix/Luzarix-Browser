//! The service itself.

use lb_api::methods::service::info::{ServiceInfo, ServiceStatus};
use lb_rpc::Empty;
use serde::Serialize;
use serde_json::Value;
use tauri::State;

use crate::error::AppResult;
use crate::service::{CLIENT, ServiceLink};

/// What the window shows about the service.
#[derive(Debug, Clone, Serialize)]
pub struct ServiceView {
    /// `service.info`.
    pub status: ServiceStatus,
    /// `session.hello` of the manager's connection (API version, methods, events).
    pub hello: Value,
    /// The manager's own name and version.
    pub client: &'static str,
}

/// `service.info`; connecting starts `lbd` when none runs.
#[tauri::command(rename_all = "snake_case")]
pub async fn service_info(link: State<'_, ServiceLink>) -> AppResult<ServiceView> {
    let status = link.call::<ServiceInfo>(&Empty::default()).await?;
    let hello = link.hello().await?;
    Ok(ServiceView {
        status,
        hello,
        client: CLIENT,
    })
}
