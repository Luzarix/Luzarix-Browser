//! `lbctl clipboard get` → `clipboard.get`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Print the clipboard.
#[derive(Debug, Args)]
pub(crate) struct GetArgs {
    /// Profile id or name.
    pub(crate) profile: String,
}

impl GetArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
        });
        ("clipboard.get", without_nulls(params))
    }
}
