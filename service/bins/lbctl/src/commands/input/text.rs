//! `lbctl input text` → `input.text`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Type text (key by key with natural timing unless `--direct`).
#[derive(Debug, Args)]
pub(crate) struct TextArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// The text.
    pub(crate) text: String,
    /// Commit the text at once.
    #[arg(long)]
    pub(crate) direct: bool,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl TextArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "text": self.text,
            "humanize": self.direct.then_some(false),
        });
        ("input.text", without_nulls(params))
    }
}
