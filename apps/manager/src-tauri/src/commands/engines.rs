//! The browser engines the service has installed.

use lb_api::methods::engines::list::{EngineList, EnginesList};
use lb_rpc::Empty;
use tauri::State;

use crate::error::AppResult;
use crate::service::ServiceLink;

/// How every command of the engines begins.
pub const COMMANDS: &str = "engines_";

/// The commands of the engines.
pub fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![engines_list]
}

/// `engines.list`: the installed engines and how far each has come.
#[tauri::command(rename_all = "snake_case")]
pub async fn engines_list(link: State<'_, ServiceLink>) -> AppResult<EngineList> {
    link.call::<EnginesList>(&Empty::default()).await
}
