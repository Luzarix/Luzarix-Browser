//! Commands of the thumbnail grid: which cards are on screen, and the newest picture of one.

use tauri::ipc::Response;
use tauri::{State, WebviewWindow};

use super::{ThumbInfo, Thumbs, picture, show};
use crate::error::AppResult;
use crate::service::ServiceLink;

/// Keeps pictures coming for the profiles `ids` only; none while the window is minimised.
#[tauri::command(rename_all = "snake_case")]
pub async fn thumbs_show(
    window: WebviewWindow,
    link: State<'_, ServiceLink>,
    thumbs: State<'_, Thumbs>,
    ids: Vec<String>,
) -> AppResult<Vec<ThumbInfo>> {
    let ids = if window.is_minimized().unwrap_or(false) {
        Vec::new()
    } else {
        ids
    };
    let mut feeds = thumbs.0.lock().await;
    Ok(show(&link, &mut feeds, &ids).await)
}

/// The newest picture of profile `id` as bytes (`picture::encode`), empty when there is none newer than `seen`.
#[tauri::command(rename_all = "snake_case")]
pub async fn thumb_picture(
    thumbs: State<'_, Thumbs>,
    id: String,
    seen: u64,
) -> AppResult<Response> {
    let mut feeds = thumbs.0.lock().await;
    let Some(feed) = feeds.get(&id) else {
        return Ok(Response::new(Vec::new()));
    };
    match picture::read(&feed.ring, seen) {
        Ok(bytes) => Ok(Response::new(bytes)),
        // The ring is gone (the profile restarted): the next round opens the delivery again.
        Err(_) => {
            feeds.remove(&id);
            Ok(Response::new(Vec::new()))
        }
    }
}
