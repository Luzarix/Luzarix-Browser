//! The browser engines the service has installed, and the installation under way.

use lb_api::methods::engines::cancel_install::EnginesCancelInstall;
use lb_api::methods::engines::install::{EngineInstallParams, EnginesInstall};
use lb_api::methods::engines::install_state::{EngineInstallState, EnginesInstallState};
use lb_api::methods::engines::list::{EngineList, EnginesList};
use lb_rpc::Empty;
use tauri::State;

use crate::error::AppResult;
use crate::service::ServiceLink;

/// How every command of the engines begins.
pub const COMMANDS: &str = "engines_";

/// The commands of the engines.
pub fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        engines_list,
        engines_install_state,
        engines_install,
        engines_cancel_install,
    ]
}

/// `engines.list`: the installed engines and how far each has come.
#[tauri::command(rename_all = "snake_case")]
pub async fn engines_list(link: State<'_, ServiceLink>) -> AppResult<EngineList> {
    link.call::<EnginesList>(&Empty::default()).await
}

/// `engines.install_state`: where the installation stands.
#[tauri::command(rename_all = "snake_case")]
pub async fn engines_install_state(link: State<'_, ServiceLink>) -> AppResult<EngineInstallState> {
    link.call::<EnginesInstallState>(&Empty::default()).await
}

/// `engines.install`: the newest release; answers when it is there.
#[tauri::command(rename_all = "snake_case")]
pub async fn engines_install(link: State<'_, ServiceLink>) -> AppResult<()> {
    let newest = EngineInstallParams::default();
    link.call::<EnginesInstall>(&newest).await.map(drop)
}

/// `engines.cancel_install`: whether a download was running.
#[tauri::command(rename_all = "snake_case")]
pub async fn engines_cancel_install(link: State<'_, ServiceLink>) -> AppResult<bool> {
    let ended = link.call::<EnginesCancelInstall>(&Empty::default()).await?;
    Ok(ended.cancelled)
}
