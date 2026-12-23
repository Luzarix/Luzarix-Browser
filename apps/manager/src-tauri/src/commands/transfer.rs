//! Profile transfer (plan §4.6): stopped profiles into one `.lbprofile` file in the Downloads folder, and a file's
//! preview and import.

use lb_api::common::delivery::FilePath;
use lb_api::common::selectors::ProfileSelector;
use lb_api::methods::profiles::export::{
    ExportInclude, ExportResult, ProfileExportParams, ProfilesExport, Protection, TransferMode,
};
use lb_api::methods::profiles::export_preview::{
    ExportPreview, ExportPreviewParams, ProfilesExportPreview,
};
use lb_api::methods::profiles::import::{ImportParams, ImportResult, OnConflict, ProfilesImport};
use lb_api::methods::profiles::import_preview::{
    ImportPreview, ImportPreviewParams, ProfilesImportPreview,
};
use serde::Deserialize;
use tauri::{AppHandle, Manager, State};

use crate::error::{AppError, AppResult};
use crate::service::ServiceLink;

/// What the Transfer dialog asks for; the file goes to the Downloads folder under `file_name`.
#[derive(Debug, Clone, Deserialize)]
pub struct ExportRequest {
    pub ids: Vec<String>,
    pub file_name: String,
    pub include: ExportInclude,
    pub protect: Protection,
    pub mode: TransferMode,
    /// Sites whose data stays home.
    #[serde(default)]
    pub exclude_sites: Vec<String>,
}

/// `profiles.export` of stopped profiles into `<Downloads>/<file_name>.lbprofile`.
#[tauri::command(rename_all = "snake_case")]
pub async fn transfer_export(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    request: ExportRequest,
) -> AppResult<ExportResult> {
    let folder = app.path().download_dir().map_err(|e| AppError {
        kind: "not_supported".into(),
        message: format!("no Downloads folder: {e}"),
        detail: None,
    })?;
    let name = file_name(&request.file_name);
    let params = ProfileExportParams {
        profiles: request.ids.into_iter().map(ProfileSelector).collect(),
        to: FilePath(folder.join(name).to_string_lossy().into_owned()),
        include: request.include,
        protect: request.protect,
        mode: request.mode,
        exclude_sites: request.exclude_sites,
    };
    link.call::<ProfilesExport>(&params).await
}

/// `profiles.export_preview`: what the profiles hold, by part and by site.
#[tauri::command(rename_all = "snake_case")]
pub async fn transfer_sizes(
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
) -> AppResult<ExportPreview> {
    let params = ExportPreviewParams {
        profiles: ids.into_iter().map(ProfileSelector).collect(),
    };
    link.call::<ProfilesExportPreview>(&params).await
}

/// `profiles.import_preview`: sender, profiles, sizes and warnings of a file; nothing is written.
#[tauri::command(rename_all = "snake_case")]
pub async fn transfer_preview(
    link: State<'_, ServiceLink>,
    path: String,
    password: Option<String>,
) -> AppResult<ImportPreview> {
    let params = ImportPreviewParams {
        path: FilePath(path),
        password: password.filter(|p| !p.is_empty()),
    };
    link.call::<ProfilesImportPreview>(&params).await
}

/// `profiles.import` of a previewed file.
#[tauri::command(rename_all = "snake_case")]
pub async fn transfer_import(
    link: State<'_, ServiceLink>,
    path: String,
    password: Option<String>,
    on_conflict: OnConflict,
    enable_extensions: bool,
) -> AppResult<ImportResult> {
    let params = ImportParams {
        path: FilePath(path),
        password: password.filter(|p| !p.is_empty()),
        on_conflict,
        enable_extensions,
    };
    link.call::<ProfilesImport>(&params).await
}

/// `<name>.lbprofile` without characters Windows refuses in file names.
fn file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let stem = cleaned
        .trim()
        .trim_end_matches(".lbprofile")
        .trim_end_matches('.');
    format!(
        "{}.lbprofile",
        if stem.is_empty() { "profiles" } else { stem }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_files_are_named_lbprofile_without_refused_characters() {
        assert_eq!(file_name("Shop: EU"), "Shop_ EU.lbprofile");
        assert_eq!(file_name("ready.lbprofile"), "ready.lbprofile");
        assert_eq!(file_name(" "), "profiles.lbprofile");
    }

    #[test]
    fn the_dialog_request_reads_with_a_password_or_recipients() {
        let request: ExportRequest = serde_json::from_str(
            r#"{"ids":["a"],"file_name":"x","include":{"caches":true},
                "protect":{"password":"correct horse battery"},"mode":"copy"}"#,
        )
        .expect("the request reads");
        assert!(request.include.caches && request.include.history);
        assert_eq!(request.mode, TransferMode::Copy);
    }
}
