//! Luzarix Browser Manager: a desktop client of the per-user service `lbd` (API `lba/1`, `docs/api.md`). The manager
//! keeps no profile library of its own: every profile action is an API call.
//!
//! - `service` — the link to `lbd`: calls, whole lists, bulk actions, the event stream that keeps the window live.
//! - `commands` — what the web interface calls (thin: params in, typed results out).
//! - `window` — the manager window and its development options.

#![forbid(unsafe_code)]

pub mod commands;
pub mod error;
pub mod live;
pub mod service;
pub mod window;

use tauri::Manager;

use crate::service::ServiceLink;
use crate::service::operations::Operations;

/// Runs the application until its window closes. Profiles keep running in the service.
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(ServiceLink::default());
            app.manage(Operations::default());
            app.manage(live::LiveViews::default());
            service::events::listen(app.handle().clone());
            window::open_main(app.handle())?;
            Ok(())
        })
        .invoke_handler(handlers())
        .run(tauri::generate_context!())
        .expect("the Tauri application could not be built");
}

/// Every command the web interface may call.
fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::about::about_info,
        commands::service::service_info,
        commands::service::settings_get,
        commands::service::settings_set,
        commands::service::transfer_identity,
        commands::fingerprint::fingerprint_generate,
        commands::fingerprint::fingerprint_validate,
        commands::fingerprint::fingerprint_catalog,
        commands::editor::profile_get,
        commands::editor::profile_save,
        commands::data::cookies_count,
        commands::data::cookies_import,
        commands::data::cookies_export,
        commands::data::storage_clear,
        commands::pages::pages_open,
        commands::transfer::transfer_export,
        commands::transfer::transfer_preview,
        commands::transfer::transfer_import,
        live::commands::live_open,
        live::commands::live_attach,
        live::commands::live_bounds,
        live::commands::live_navigate,
        live::commands::live_history,
        live::dialogs::live_dialog_answer,
        live::pages::live_pages,
        live::pages::live_page_open,
        live::pages::live_page_activate,
        live::pages::live_page_close,
        live::pages::live_picture,
        commands::operations::bulk_cancel,
        commands::profiles::profiles_all,
        commands::profiles::profiles_create,
        commands::profiles::profiles_start,
        commands::profiles::profiles_stop,
        commands::profiles::profiles_delete,
        commands::profiles::profiles_move,
        commands::profiles::profiles_clone,
        commands::proxies::proxies_all,
        commands::proxies::proxies_add,
        commands::proxies::proxies_import,
        commands::proxies::proxies_check,
        commands::proxies::proxies_rotate,
        commands::proxies::proxies_delete,
        commands::proxies::profiles_assign_proxy,
    ]
}
