//! The folders of the profiles: the list with the empty ones, and what can be done with one.

use lb_api::methods::folders::create::{FolderCreateParams, FoldersCreate};
use lb_api::methods::folders::delete::{FolderDeleteParams, FoldersDelete};
use lb_api::methods::folders::info::FolderInfo;
use lb_api::methods::folders::list::FoldersList;
use lb_api::methods::folders::rename::{FolderRenameParams, FoldersRename};
use lb_api::methods::folders::set_color::{FolderColorParams, FoldersSetColor};
use lb_profile_schema::profile::{FolderName, ProfileColor};
use lb_rpc::Empty;
use tauri::State;

use crate::error::AppResult;
use crate::service::ServiceLink;

/// How every command of the folders begins.
pub const COMMANDS: &str = "folders_";

/// The commands of the folders.
pub fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        folders_list,
        folders_create,
        folders_rename,
        folders_set_color,
        folders_delete,
    ]
}

/// `folders.list`: every folder, ordered by name.
#[tauri::command(rename_all = "snake_case")]
pub async fn folders_list(link: State<'_, ServiceLink>) -> AppResult<Vec<FolderInfo>> {
    let list = link.call::<FoldersList>(&Empty::default()).await?;
    Ok(list.folders)
}

/// `folders.create`.
#[tauri::command(rename_all = "snake_case")]
pub async fn folders_create(
    link: State<'_, ServiceLink>,
    name: String,
    color: Option<ProfileColor>,
) -> AppResult<FolderInfo> {
    let params = FolderCreateParams {
        name: FolderName(name),
        color,
    };
    link.call::<FoldersCreate>(&params).await
}

/// `folders.rename`: with all of its profiles.
#[tauri::command(rename_all = "snake_case")]
pub async fn folders_rename(
    link: State<'_, ServiceLink>,
    folder: String,
    name: String,
    force: bool,
) -> AppResult<FolderInfo> {
    let params = FolderRenameParams {
        folder: FolderName(folder),
        name: FolderName(name),
        force,
    };
    link.call::<FoldersRename>(&params).await
}

/// `folders.set_color`: a colour mark, or none.
#[tauri::command(rename_all = "snake_case")]
pub async fn folders_set_color(
    link: State<'_, ServiceLink>,
    folder: String,
    color: Option<ProfileColor>,
) -> AppResult<FolderInfo> {
    let params = FolderColorParams {
        folder: FolderName(folder),
        color,
    };
    link.call::<FoldersSetColor>(&params).await
}

/// `folders.delete`: its profiles stay; resolves to how many were in it.
#[tauri::command(rename_all = "snake_case")]
pub async fn folders_delete(
    link: State<'_, ServiceLink>,
    folder: String,
    force: bool,
) -> AppResult<u64> {
    let params = FolderDeleteParams {
        folder: FolderName(folder),
        force,
    };
    let deleted = link.call::<FoldersDelete>(&params).await?;
    Ok(deleted.profiles)
}
