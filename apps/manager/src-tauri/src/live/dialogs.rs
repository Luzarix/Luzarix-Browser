//! The dialogs of an offscreen page in its live window: Chrome's own have no place in the frames, so the window shows what
//! they ask and answers over the API.

use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_api::methods::dialogs::answer::{AnswerParams, DialogsAnswer};
use serde::Deserialize;
use serde_json::Value;
use tauri::{AppHandle, State};

use super::tell;
use crate::error::AppResult;
use crate::service::ServiceLink;

/// Tells a live window that a page of its profile opened a dialog (`dialog.opened` as it is).
const EVENT: &str = "live-dialog";

/// Passes `dialog.opened` on to the live window of its profile, when one is open.
pub fn opened(app: &AppHandle, params: &Value) {
    tell(app, params, EVENT, params.clone());
}

/// What the person answered.
#[derive(Debug, Deserialize)]
pub struct Answer {
    accept: bool,
    text: Option<String>,
    username: Option<String>,
    password: Option<String>,
}

/// Answers the open dialog of a page.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_dialog_answer(
    link: State<'_, ServiceLink>,
    id: String,
    page: PageId,
    answer: Answer,
) -> AppResult<()> {
    let params = AnswerParams {
        profile: ProfileSelector(id),
        page: Some(page),
        accept: answer.accept,
        text: answer.text,
        username: answer.username,
        password: answer.password,
    };
    link.call::<DialogsAnswer>(&params).await.map(drop)
}
