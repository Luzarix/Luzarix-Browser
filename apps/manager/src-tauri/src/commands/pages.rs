//! What the Check screen asks of a running profile: a check site opened in its own window, the leak check.

use lb_api::common::selectors::{ProfileSelector, ProfileTarget};
use lb_api::common::wait::WaitUntil;
use lb_api::methods::pages::open::{PageOpenParams, PagesOpen};
use lb_api::methods::profiles::check_leaks::{LeakReport, ProfilesCheckLeaks};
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

/// Looks for ways past the route of the running profile `id` (about ten seconds).
#[tauri::command(rename_all = "snake_case")]
pub async fn profile_check_leaks(
    link: State<'_, ServiceLink>,
    id: String,
) -> AppResult<LeakReport> {
    let params = ProfileTarget {
        profile: ProfileSelector(id),
    };
    link.call::<ProfilesCheckLeaks>(&params).await
}
