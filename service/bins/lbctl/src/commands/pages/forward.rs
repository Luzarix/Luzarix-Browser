//! `lbctl pages forward` → `pages.forward`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Go forward in a page's history.
#[derive(Debug, Args)]
pub(crate) struct ForwardArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl ForwardArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
        });
        ("pages.forward", without_nulls(params))
    }
}
