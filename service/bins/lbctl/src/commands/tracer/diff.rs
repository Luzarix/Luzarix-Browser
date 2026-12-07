//! `lbctl tracer diff` → `tracer.diff`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Changes of the model since a revision.
#[derive(Debug, Args)]
pub(crate) struct DiffArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// The revision to compare with (from an earlier snapshot).
    pub(crate) since: u64,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl DiffArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({"profile": self.profile, "page": self.page, "since": self.since});
        ("tracer.diff", without_nulls(params))
    }
}
