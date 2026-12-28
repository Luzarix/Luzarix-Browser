//! `lbctl folders delete` → `folders.delete`.

use clap::Args;
use serde_json::{Value, json};

/// Remove a folder; its profiles stay.
#[derive(Debug, Args)]
pub(crate) struct DeleteArgs {
    /// The folder.
    pub(crate) folder: String,
    /// Also when another program made profiles in it.
    #[arg(long)]
    pub(crate) force: bool,
}

impl DeleteArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "folders.delete",
            json!({"folder": self.folder, "force": self.force}),
        )
    }
}
