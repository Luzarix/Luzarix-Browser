//! `lbctl pages activate` → `pages.activate`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Make a page the active one.
#[derive(Debug, Args)]
pub(crate) struct ActivateArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Page id.
    pub(crate) page: String,
}

impl ActivateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
        });
        ("pages.activate", without_nulls(params))
    }
}
