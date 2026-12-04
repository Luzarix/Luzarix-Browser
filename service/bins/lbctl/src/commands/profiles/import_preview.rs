//! `lbctl profiles import-preview` → `profiles.import_preview`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::{absolute, without_nulls};

/// Open and check a `.lbprofile` file without importing it.
#[derive(Debug, Args)]
pub(crate) struct ImportPreviewArgs {
    /// The file.
    pub(crate) file: String,
    /// Password, for a file protected by one.
    #[arg(long)]
    pub(crate) password: Option<String>,
}

impl ImportPreviewArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.import_preview",
            without_nulls(json!({"path": absolute(&self.file), "password": self.password})),
        )
    }
}
