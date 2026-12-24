//! A running profile's cookies and stored data (the editor's Data tab): how many cookies it has, cookie text in,
//! cookies out to a file in the Downloads folder, and clearing kinds of stored data.

use lb_api::common::delivery::{Delivery, FilePath};
use lb_api::common::selectors::ProfileSelector;
use lb_api::methods::cookies::cookie::CookieFormat;
use lb_api::methods::cookies::export::{CookiesExport, CookiesExportParams};
use lb_api::methods::cookies::get::{CookiesGet, CookiesGetParams};
use lb_api::methods::cookies::import::{CookiesImport, CookiesImportParams};
use lb_api::methods::storage::clear::{StorageClear, StorageClearParams, StorageType};
use tauri::{AppHandle, Manager, State};

use crate::error::{AppError, AppResult};
use crate::service::ServiceLink;

/// How many cookies the running profile has.
#[tauri::command(rename_all = "snake_case")]
pub async fn cookies_count(link: State<'_, ServiceLink>, id: String) -> AppResult<usize> {
    let params = CookiesGetParams {
        profile: ProfileSelector(id),
        urls: Vec::new(),
        domain: None,
    };
    Ok(link.call::<CookiesGet>(&params).await?.cookies.len())
}

/// Stores the cookies of `text` (JSON or Netscape); returns how many were stored.
#[tauri::command(rename_all = "snake_case")]
pub async fn cookies_import(
    link: State<'_, ServiceLink>,
    id: String,
    format: CookieFormat,
    text: String,
) -> AppResult<u64> {
    let params = CookiesImportParams {
        profile: ProfileSelector(id),
        format,
        text,
    };
    Ok(link.call::<CookiesImport>(&params).await?.count)
}

/// Writes every cookie of the profile to `<Downloads>/<file_name>`; returns the file's path.
#[tauri::command(rename_all = "snake_case")]
pub async fn cookies_export(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    id: String,
    format: CookieFormat,
    file_name: String,
) -> AppResult<String> {
    let folder = app.path().download_dir().map_err(|e| AppError {
        kind: "not_supported".into(),
        message: format!("no Downloads folder: {e}"),
        detail: None,
    })?;
    let path = folder
        .join(safe_name(&file_name))
        .to_string_lossy()
        .into_owned();
    let params = CookiesExportParams {
        profile: ProfileSelector(id),
        format,
        to: Delivery::File(FilePath(path.clone())),
    };
    link.call::<CookiesExport>(&params).await?;
    Ok(path)
}

/// Clears the kinds of stored data; returns how many kinds were cleared.
#[tauri::command(rename_all = "snake_case")]
pub async fn storage_clear(
    link: State<'_, ServiceLink>,
    id: String,
    types: Vec<StorageType>,
) -> AppResult<u64> {
    let params = StorageClearParams {
        profile: ProfileSelector(id),
        types,
        origins: Vec::new(),
    };
    Ok(link.call::<StorageClear>(&params).await?.count)
}

/// A file name without characters Windows refuses (`<>:"/\|?*` and control characters).
pub fn safe_name(name: &str) -> String {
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
    let trimmed = cleaned.trim().trim_end_matches('.');
    if trimmed.is_empty() {
        "cookies.txt".into()
    } else {
        trimmed.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_lose_the_characters_windows_refuses() {
        assert_eq!(
            safe_name("Shop: 1/2 cookies.json"),
            "Shop_ 1_2 cookies.json"
        );
        assert_eq!(safe_name("  ..  "), "cookies.txt");
    }
}
