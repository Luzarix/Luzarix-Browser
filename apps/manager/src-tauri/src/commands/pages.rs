//! Pages of a running profile: the Check screen opens a check site in the profile's own window.

use lb_api::common::selectors::ProfileSelector;
use lb_api::common::wait::WaitUntil;
use lb_api::methods::pages::open::{PageOpenParams, PagesOpen};
use tauri::State;

use crate::error::AppResult;
use crate::service::ServiceLink;

/// Opens `url` in a new tab of the running profile `id`, in front; returns once the page is committed.
#[tauri::command(rename_all = "snake_case")]
pub async fn pages_open(link: State<'_, ServiceLink>, id: String, url: String) -> AppResult<()> {
    let params = PageOpenParams {
        profile: ProfileSelector(id),
        url: Some(url),
        background: false,
        wait: WaitUntil::Commit,
        timeout_ms: None,
    };
    link.call::<PagesOpen>(&params).await.map(drop)
}
