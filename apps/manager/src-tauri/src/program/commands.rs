//! What the Settings screen shows of the program, and what it asks of its updates.

use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::copy;
use super::preferences::{self, Preferences, UpdateMode};
use super::updates::{ProgramUpdates, Stage, has_key};
use crate::error::{AppError, AppResult};

/// The program as the Settings screen shows it.
#[derive(Debug, Clone, Serialize)]
pub struct ProgramView {
    version: &'static str,
    /// Whether everything is kept beside the program.
    portable: bool,
    preferences: Preferences,
    update: Stage,
}

/// The program's version, the person's choice and where an update stands.
#[tauri::command]
pub fn program_info(app: AppHandle, updates: tauri::State<'_, ProgramUpdates>) -> ProgramView {
    let update = if has_key(&app) {
        updates.stage()
    } else {
        Stage::Off
    };
    ProgramView {
        version: env!("CARGO_PKG_VERSION"),
        portable: copy::is_portable(),
        preferences: preferences::read(),
        update,
    }
}

/// Stores the person's choice.
#[tauri::command]
pub fn program_preferences(preferences: Preferences) -> AppResult<()> {
    preferences::write(preferences).map_err(|error| AppError {
        kind: "internal_error".into(),
        message: error.to_string(),
        detail: None,
    })
}

/// Looks for a newer version now.
#[tauri::command]
pub async fn program_check(app: AppHandle) {
    let updates = app.state::<ProgramUpdates>().inner().clone();
    let automatic = preferences::read().updates == UpdateMode::Auto;
    updates.check(&app, automatic).await;
}

/// Downloads the version found.
#[tauri::command]
pub async fn program_download(app: AppHandle) {
    let updates = app.state::<ProgramUpdates>().inner().clone();
    updates.download(&app).await;
}

/// Installs the downloaded version now and opens the manager again.
#[tauri::command]
pub fn program_install(app: AppHandle, updates: tauri::State<'_, ProgramUpdates>) {
    updates.install(&app, true);
}
