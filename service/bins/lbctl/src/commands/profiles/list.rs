//! `lbctl profiles list` → `profiles.list`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// List profiles.
#[derive(Debug, Args)]
pub(crate) struct ListArgs {
    /// Only this status (`running`, `stopped`, ...).
    #[arg(long)]
    pub(crate) state: Option<String>,
    /// Text in the name, notes or tags.
    #[arg(long)]
    pub(crate) search: Option<String>,
    /// Only this folder.
    #[arg(long)]
    pub(crate) folder: Option<String>,
}

impl ListArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.list",
            without_nulls(
                json!({"status": self.state, "search": self.search, "folder": self.folder}),
            ),
        )
    }
}
