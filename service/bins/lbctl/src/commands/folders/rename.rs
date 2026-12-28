//! `lbctl folders rename` → `folders.rename`.

use clap::Args;
use serde_json::{Value, json};

/// Give a folder another name, for all of its profiles.
#[derive(Debug, Args)]
pub(crate) struct RenameArgs {
    /// The folder.
    pub(crate) folder: String,
    /// Its name from now on.
    pub(crate) name: String,
    /// Also when another program made profiles in it.
    #[arg(long)]
    pub(crate) force: bool,
}

impl RenameArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "folders.rename",
            json!({"folder": self.folder, "name": self.name, "force": self.force}),
        )
    }
}
