//! `lbctl pages reload` → `pages.reload`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Reload a page.
#[derive(Debug, Args)]
pub(crate) struct ReloadArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl ReloadArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
        });
        ("pages.reload", without_nulls(params))
    }
}
