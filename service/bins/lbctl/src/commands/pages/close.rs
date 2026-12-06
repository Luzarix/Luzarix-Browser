//! `lbctl pages close` → `pages.close`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Close a page.
#[derive(Debug, Args)]
pub(crate) struct CloseArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Page id.
    pub(crate) page: String,
}

impl CloseArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
        });
        ("pages.close", without_nulls(params))
    }
}
