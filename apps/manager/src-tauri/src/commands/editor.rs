//! The profile editor: a whole profile to edit, and saving the changed sections at the revision it was read at.

use lb_api::common::selectors::{ProfileSelector, ProfileTarget};
use lb_api::methods::profiles::get::ProfilesGet;
use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::profiles::update::{ProfileUpdateParams, ProfilesUpdate};
use tauri::State;

use crate::error::AppResult;
use crate::service::ServiceLink;

/// `profiles.get`: the profile, its pinned values and its run status.
#[tauri::command(rename_all = "snake_case")]
pub async fn profile_get(link: State<'_, ServiceLink>, id: String) -> AppResult<ProfileInfo> {
    let target = ProfileTarget {
        profile: ProfileSelector(id),
    };
    link.call::<ProfilesGet>(&target).await
}

/// `profiles.update` as the editor builds it: only the changed sections, `if_revision` set to the revision it read.
#[tauri::command(rename_all = "snake_case")]
pub async fn profile_save(
    link: State<'_, ServiceLink>,
    params: ProfileUpdateParams,
) -> AppResult<ProfileInfo> {
    link.call::<ProfilesUpdate>(&params).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_editor_sends_only_the_sections_it_changed() {
        let params: ProfileUpdateParams = serde_json::from_str(
            r#"{"profile":"Shop 1","if_revision":7,"locks":["device.cpu.cores"],
                "start":{"window_mode":"visible","restore_session":true}}"#,
        )
        .expect("the editor's params read");
        assert_eq!(params.if_revision, Some(7));
        assert!(params.device.is_none() && params.noise.is_none());
        assert_eq!(params.locks.as_deref().map(<[_]>::len), Some(1));
    }
}
