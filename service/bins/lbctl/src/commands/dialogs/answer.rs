//! `lbctl dialogs answer` → `dialogs.answer`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Answer the open dialog (dismiss unless `--accept`).
#[derive(Debug, Args)]
pub(crate) struct AnswerArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Accept instead of dismissing.
    #[arg(long)]
    pub(crate) accept: bool,
    /// Text for a prompt.
    #[arg(long)]
    pub(crate) text: Option<String>,
    /// Name for a login dialog.
    #[arg(long)]
    pub(crate) username: Option<String>,
    /// Password for a login dialog.
    #[arg(long)]
    pub(crate) password: Option<String>,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl AnswerArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "accept": self.accept,
            "text": self.text,
            "username": self.username,
            "password": self.password,
        });
        ("dialogs.answer", without_nulls(params))
    }
}
