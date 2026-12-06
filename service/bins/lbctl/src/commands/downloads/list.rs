//! `lbctl downloads list` → `downloads.list`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// List the downloads.
#[derive(Debug, Args)]
pub(crate) struct ListArgs {
    /// Profile id or name.
    pub(crate) profile: String,
}

impl ListArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
        });
        ("downloads.list", without_nulls(params))
    }
}
