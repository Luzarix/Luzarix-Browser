//! The tabs of a live window: list, open, activate, close, and the picture of the active one. The window hears of every
//! change of its profile's pages (`live-pages`) and asks for the list again.

use lb_api::common::delivery::{Delivery, FilePath, ImageFormat};
use lb_api::common::selectors::{PageId, ProfileSelector, ProfileTarget};
use lb_api::common::wait::WaitUntil;
use lb_api::methods::pages::activate::PagesActivate;
use lb_api::methods::pages::close::PagesClose;
use lb_api::methods::pages::info::{PageInfo, PageRef};
use lb_api::methods::pages::list::PagesList;
use lb_api::methods::pages::open::{PageOpenParams, PagesOpen};
use lb_api::methods::pages::screenshot::{PagesScreenshot, ScreenshotParams};
use serde_json::Value;
use tauri::{AppHandle, Manager, State};

use super::{failure, tell};
use crate::commands::data::safe_name;
use crate::error::AppResult;
use crate::service::ServiceLink;

/// Tells a live window that the pages of its profile changed.
const EVENT: &str = "live-pages";

/// Passes a page event (its payload) on to the live window of its profile, when one is open.
pub fn changed(app: &AppHandle, params: &Value) {
    tell(app, params, EVENT, ());
}

/// The profile's pages in tab order.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_pages(link: State<'_, ServiceLink>, id: String) -> AppResult<Vec<PageInfo>> {
    let target = ProfileTarget {
        profile: ProfileSelector(id),
    };
    Ok(link.call::<PagesList>(&target).await?.pages)
}

/// Opens a blank tab and makes it the active one.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_page_open(link: State<'_, ServiceLink>, id: String) -> AppResult<()> {
    let params = PageOpenParams {
        profile: ProfileSelector(id),
        url: None,
        background: false,
        wait: WaitUntil::Commit,
        timeout_ms: None,
    };
    link.call::<PagesOpen>(&params).await.map(drop)
}

/// Makes a tab the active one.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_page_activate(
    link: State<'_, ServiceLink>,
    id: String,
    page: PageId,
) -> AppResult<()> {
    let profile = ProfileSelector(id);
    link.call::<PagesActivate>(&PageRef { profile, page })
        .await
        .map(drop)
}

/// Closes a tab.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_page_close(
    link: State<'_, ServiceLink>,
    id: String,
    page: PageId,
) -> AppResult<()> {
    let profile = ProfileSelector(id);
    link.call::<PagesClose>(&PageRef { profile, page })
        .await
        .map(drop)
}

/// Writes a picture of the active page to `<Downloads>/<file_name>`; returns the file's path.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_picture(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    id: String,
    file_name: String,
) -> AppResult<String> {
    let folder = app.path().download_dir();
    let folder = folder.map_err(|error| failure(format!("no Downloads folder: {error}")))?;
    let path = folder.join(safe_name(&file_name));
    let path = path.to_string_lossy().into_owned();
    let params = ScreenshotParams {
        profile: ProfileSelector(id),
        page: None,
        full_page: false,
        clip: None,
        format: ImageFormat::Png,
        quality: None,
        to: Delivery::File(FilePath(path.clone())),
    };
    link.call::<PagesScreenshot>(&params).await?;
    Ok(path)
}
