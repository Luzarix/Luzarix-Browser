//! Proxies.

use lb_api::methods::proxies::info::ProxyInfo;
use tauri::State;

use crate::error::AppResult;
use crate::service::{ServiceLink, listing};

/// Every proxy of the list (the profile table shows each profile's proxy as a chip).
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_all(link: State<'_, ServiceLink>) -> AppResult<Vec<ProxyInfo>> {
    listing::proxies(&link).await
}
