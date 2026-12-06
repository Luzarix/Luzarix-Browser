//! `lbctl clipboard set` → `clipboard.set`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Put text into the clipboard.
#[derive(Debug, Args)]
pub(crate) struct SetArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// The text.
    pub(crate) text: String,
}

impl SetArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "content": {"text": self.text},
        });
        ("clipboard.set", without_nulls(params))
    }
}
