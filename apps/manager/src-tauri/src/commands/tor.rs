//! The Tor network: how the program is connected to it, and the countries it can be left in.

use lb_api::methods::tor::countries::{TorCountries, TorCountryList};
use lb_api::methods::tor::status::{TorState, TorStatus};
use lb_rpc::Empty;
use tauri::State;

use crate::error::AppResult;
use crate::service::ServiceLink;

/// How the program is connected to the Tor network; changes follow as `tor.state` events.
#[tauri::command(rename_all = "snake_case")]
pub async fn tor_status(link: State<'_, ServiceLink>) -> AppResult<TorState> {
    link.call::<TorStatus>(&Empty::default()).await
}

/// The countries with exits, those with the most first.
#[tauri::command(rename_all = "snake_case")]
pub async fn tor_countries(link: State<'_, ServiceLink>) -> AppResult<TorCountryList> {
    link.call::<TorCountries>(&Empty::default()).await
}
