//! The service itself.

use lb_api::methods::engines::list::{EngineList, EnginesList};
use lb_api::methods::service::info::{ServiceInfo, ServiceStatus};
use lb_api::methods::service::remote_access::{
    RemoteAccessStatus, RemoteAccessToken, ServiceRemoteAccessReplaceToken,
    ServiceRemoteAccessStatus, ServiceRemoteAccessToken,
};
use lb_api::methods::service::settings::ServiceSettings;
use lb_api::methods::service::settings_get::ServiceSettingsGet;
use lb_api::methods::service::settings_set::{ServiceSettingsSet, SettingsSetParams};
use lb_api::methods::transfer::identity::{TransferIdentity, TransferIdentityInfo};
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

/// `engines.list`: the installed engines and how far each has come.
#[tauri::command(rename_all = "snake_case")]
pub async fn engines_list(link: State<'_, ServiceLink>) -> AppResult<EngineList> {
    link.call::<EnginesList>(&Empty::default()).await
}

/// `service.settings.get`: the service's settings.
#[tauri::command(rename_all = "snake_case")]
pub async fn settings_get(link: State<'_, ServiceLink>) -> AppResult<ServiceSettings> {
    link.call::<ServiceSettingsGet>(&Empty::default()).await
}

/// `service.settings.set`: replaces every setting; returns them as stored.
#[tauri::command(rename_all = "snake_case")]
pub async fn settings_set(
    link: State<'_, ServiceLink>,
    settings: ServiceSettings,
) -> AppResult<ServiceSettings> {
    link.call::<ServiceSettingsSet>(&SettingsSetParams { settings })
        .await
}

/// `service.remote_access.status`: where the service listens to the network now.
#[tauri::command(rename_all = "snake_case")]
pub async fn remote_access_status(link: State<'_, ServiceLink>) -> AppResult<RemoteAccessStatus> {
    link.call::<ServiceRemoteAccessStatus>(&Empty::default())
        .await
}

/// `service.remote_access.token`: for the clipboard, when the user asks for it.
#[tauri::command(rename_all = "snake_case")]
pub async fn remote_access_token(link: State<'_, ServiceLink>) -> AppResult<RemoteAccessToken> {
    link.call::<ServiceRemoteAccessToken>(&Empty::default())
        .await
}

/// `service.remote_access.replace_token`: disconnects whoever used the old one.
#[tauri::command(rename_all = "snake_case")]
pub async fn remote_access_replace_token(
    link: State<'_, ServiceLink>,
) -> AppResult<RemoteAccessToken> {
    link.call::<ServiceRemoteAccessReplaceToken>(&Empty::default())
        .await
}

/// `transfer.identity`: this computer's recipient code for profile transfer files.
#[tauri::command(rename_all = "snake_case")]
pub async fn transfer_identity(link: State<'_, ServiceLink>) -> AppResult<TransferIdentityInfo> {
    link.call::<TransferIdentity>(&Empty::default()).await
}
