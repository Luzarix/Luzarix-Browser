//! Extensions of the profiles (the editor's Extensions tab, "Add an extension" for the selected profiles): what a
//! profile has, adding from a file, a folder or the library, the switches, removing. Changes are bulk calls: one
//! profile or many, each with its outcome.

use std::sync::{Arc, OnceLock};

use lb_api::common::delivery::FilePath;
use lb_api::common::selectors::{ProfileSelector, ProfileTarget};
use lb_api::methods::extensions::install::{ExtensionsInstall, InstallParams};
use lb_api::methods::extensions::library::{ExtensionsLibraryList, PackageId, PackageInfo};
use lb_api::methods::extensions::list::{ExtensionInfo, ExtensionsList};
use lb_api::methods::extensions::remove::{ExtensionsRemove, RemoveParams};
use lb_api::methods::extensions::update::{ExtensionUpdateParams, ExtensionsUpdate};
use lb_profile_schema::start::ExtensionId;
use lb_rpc::Empty;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::oneshot;

use crate::error::{AppError, AppResult};
use crate::service::ServiceLink;
use crate::service::bulk::{self, Outcome, Watch};
use crate::service::operations;

/// The files the dialog offers besides folders.
const FILES: [&str; 2] = ["crx", "zip"];
/// Detail of the service's `conflict`: the profile has a newer version (the window has a text for it).
const OLDER: &str = "extension_older";

/// How every command of the extensions begins.
pub const COMMANDS: &str = "extensions_";

/// The commands of the extensions.
pub fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        extensions_list,
        extensions_library,
        extensions_choose,
        extensions_install,
        extensions_update,
        extensions_remove,
    ]
}

/// Where a new extension comes from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// A folder, a `.crx` or a `.zip` file.
    Path(String),
    /// A package of the library.
    Package(String),
}

/// What came of adding an extension to profiles.
#[derive(Debug, Serialize)]
pub struct Added {
    /// Its name, once a profile has it.
    pub name: Option<String>,
    pub outcomes: Vec<Outcome>,
}

/// The switches of an extension; what is not given stays.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Switches {
    pub enabled: Option<bool>,
    pub pinned: Option<bool>,
}

/// The extensions of a profile, running or stopped.
#[tauri::command(rename_all = "snake_case")]
pub async fn extensions_list(
    link: State<'_, ServiceLink>,
    id: String,
) -> AppResult<Vec<ExtensionInfo>> {
    let target = ProfileTarget {
        profile: ProfileSelector(id),
    };
    Ok(link.call::<ExtensionsList>(&target).await?.extensions)
}

/// The packages added before.
#[tauri::command(rename_all = "snake_case")]
pub async fn extensions_library(link: State<'_, ServiceLink>) -> AppResult<Vec<PackageInfo>> {
    let list = link.call::<ExtensionsLibraryList>(&Empty {}).await?;
    Ok(list.packages)
}

/// Asks for a folder or a file; `None`: nothing was chosen.
#[tauri::command(rename_all = "snake_case")]
pub async fn extensions_choose(
    window: WebviewWindow,
    folder: bool,
    title: String,
) -> Option<String> {
    let (answer, chosen) = oneshot::channel();
    let dialog = window.dialog().file().set_parent(&window).set_title(title);
    let done = move |path| drop(answer.send(path));
    if folder {
        dialog.pick_folder(done);
    } else {
        dialog.add_filter("CRX, ZIP", &FILES).pick_file(done);
    }
    let path = chosen.await.ok()??.into_path().ok()?;
    Some(path.to_string_lossy().into_owned())
}

/// Adds an extension to every profile of `ids`, switched on.
#[tauri::command(rename_all = "snake_case")]
pub async fn extensions_install(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    source: Source,
    force: bool,
    operation: Option<String>,
) -> AppResult<Added> {
    let watch = operations::watch(&app, operation, ids.len());
    let name = Arc::new(OnceLock::new());
    let told = name.clone();
    let outcomes = bulk::each(&link, ids, watch, move |link, id| {
        let params = install_params(id, source.clone(), force);
        let told = told.clone();
        async move {
            let installed = link.call::<ExtensionsInstall>(&params).await;
            let _ = told.set(installed.map_err(named)?.name);
            Ok(())
        }
    })
    .await;
    Ok(Added {
        name: name.get().cloned(),
        outcomes,
    })
}

/// Switches an extension of the profiles on or off, pins or unpins its button.
#[tauri::command(rename_all = "snake_case")]
pub async fn extensions_update(
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    extension: String,
    switches: Switches,
    force: bool,
) -> AppResult<Vec<Outcome>> {
    Ok(bulk::each(&link, ids, Watch::quiet(), move |link, id| {
        let params = ExtensionUpdateParams {
            profile: ProfileSelector(id),
            force,
            extension: ExtensionId(extension.clone()),
            enabled: switches.enabled,
            pinned: switches.pinned,
        };
        async move { link.call::<ExtensionsUpdate>(&params).await.map(drop) }
    })
    .await)
}

/// Removes an extension and its data from the profiles.
#[tauri::command(rename_all = "snake_case")]
pub async fn extensions_remove(
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    extension: String,
    force: bool,
) -> AppResult<Vec<Outcome>> {
    Ok(bulk::each(&link, ids, Watch::quiet(), move |link, id| {
        let params = RemoveParams {
            profile: ProfileSelector(id),
            force,
            extension: ExtensionId(extension.clone()),
        };
        async move { link.call::<ExtensionsRemove>(&params).await.map(drop) }
    })
    .await)
}

fn install_params(id: String, source: Source, force: bool) -> InstallParams {
    let (path, package) = match source {
        Source::Path(path) => (Some(FilePath(path)), None),
        Source::Package(package) => (None, Some(PackageId(package))),
    };
    InstallParams {
        profile: ProfileSelector(id),
        force,
        path,
        package,
        enable: true,
        pin: None,
    }
}

/// A `conflict` of an installation always means an older version than the installed one.
fn named(error: AppError) -> AppError {
    if error.kind == "conflict" {
        return AppError {
            detail: Some(OLDER.into()),
            ..error
        };
    }
    error
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_is_a_path_or_a_package() {
        let path: Source = serde_json::from_str(r#"{"path":"C:\\notes.crx"}"#).expect("a path");
        let params = install_params("a".into(), path, false);
        assert_eq!(params.path, Some(FilePath("C:\\notes.crx".into())));
        assert_eq!((params.package, params.enable), (None, true));
        let package: Source = serde_json::from_str(r#"{"package":"0f"}"#).expect("a package");
        let params = install_params("a".into(), package, true);
        assert_eq!((params.path, params.force), (None, true));
        assert_eq!(params.package, Some(PackageId("0f".into())));
    }

    #[test]
    fn an_older_version_is_named() {
        let error = |kind: &str| AppError {
            kind: kind.into(),
            message: "text".into(),
            detail: Some("2.0".into()),
        };
        assert_eq!(named(error("conflict")).detail.as_deref(), Some(OLDER));
        assert_eq!(named(error("not_found")).detail.as_deref(), Some("2.0"));
    }
}
