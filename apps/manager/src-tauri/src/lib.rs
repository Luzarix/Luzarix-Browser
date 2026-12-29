//! Luzarix Browser Manager: a desktop client of the per-user service `lbd` (API `lba/1`, `docs/reference/api.md`). The
//! manager keeps no profile library of its own: every profile action is an API call.
//!
//! - `service` — the link to `lbd`: calls, whole lists, bulk actions, the event stream that keeps the window live.
//! - `commands` — what the web interface calls (thin: params in, typed results out).
//! - `program` — the program's own updates and the files opened with it.
//! - `window` — the manager window and its development options.

#![forbid(unsafe_code)]

pub mod commands;
pub mod error;
pub mod live;
pub mod program;
pub mod service;
pub mod thumbs;
pub mod window;

use tauri::ipc::Invoke;
use tauri::{Manager, RunEvent};

use crate::commands::{engines, extensions, folders};
use crate::program::opened::{self, OpenedFiles};
use crate::program::updates::{self, ProgramUpdates};
use crate::program::{copy, needs};
use crate::service::ServiceLink;
use crate::service::operations::Operations;

/// Runs the application until its window closes. Profiles keep running in the service.
pub fn run() {
    if !needs::are_met() {
        return;
    }
    let mut context = tauri::generate_context!();
    let identifier = &mut context.config_mut().identifier;
    *identifier = copy::identifier(identifier);
    let mut builder = tauri::Builder::default();
    // One copy per user, and the files the system opens go to it; one with a data folder of its own is apart.
    if std::env::var_os(lb_platform::paths::DATA_DIR_VARIABLE).is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(
            |app, arguments, folder| opened::take_over(app, &arguments, folder.as_ref()),
        ));
    }
    let app = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            app.manage(ServiceLink::default());
            app.manage(Operations::default());
            app.manage(live::LiveViews::default());
            app.manage(thumbs::Thumbs::default());
            app.manage(OpenedFiles::default());
            app.manage(ProgramUpdates::default());
            service::events::listen(app.handle().clone());
            window::open_main(app.handle())?;
            let arguments: Vec<String> = std::env::args().collect();
            opened::take_over(app.handle(), &arguments, &std::env::current_dir()?);
            updates::follow(app.handle().clone());
            Ok(())
        })
        .invoke_handler(handlers())
        .build(context)
        .expect("the Tauri application could not be built");
    app.run(|app, event| {
        if let RunEvent::Exit = event {
            app.state::<ProgramUpdates>().install(app, false);
        }
    });
}

/// Every command the web interface may call; those of the live views, the extensions, the engines and the folders are
/// listed with them.
fn handlers() -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    let (live, extensions) = (live::handlers(), extensions::handlers());
    let (engines, folders) = (engines::handlers(), folders::handlers());
    let others = window_handlers();
    move |invoke| {
        let command = invoke.message.command();
        if command.starts_with(live::COMMANDS) {
            live(invoke)
        } else if command.starts_with(extensions::COMMANDS) {
            extensions(invoke)
        } else if command.starts_with(engines::COMMANDS) {
            engines(invoke)
        } else if command.starts_with(folders::COMMANDS) {
            folders(invoke)
        } else {
            others(invoke)
        }
    }
}

fn window_handlers() -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::about::about_info,
        commands::service::service_info,
        commands::service::settings_get,
        commands::service::settings_set,
        commands::service::remote_access_status,
        commands::service::remote_access_token,
        commands::service::remote_access_replace_token,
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
        commands::pages::profile_check_leaks,
        commands::transfer::transfer_export,
        commands::transfer::transfer_sizes,
        commands::transfer::transfer_preview,
        commands::transfer::transfer_import,
        opened::opened_files,
        program::commands::program_info,
        program::commands::program_preferences,
        program::commands::program_check,
        program::commands::program_download,
        program::commands::program_install,
        thumbs::commands::thumbs_show,
        thumbs::commands::thumb_picture,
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
        commands::proxies::proxies_check_url,
        commands::proxies::proxies_rotate,
        commands::proxies::proxies_label,
        commands::proxies::proxies_delete,
        commands::routes::profiles_assign_route,
        commands::routes::profiles_change_exit,
        commands::tor::tor_status,
        commands::tor::tor_countries,
    ]
}
