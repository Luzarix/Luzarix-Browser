//! `lbctl profiles import` → `profiles.import`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::{absolute, without_nulls};

/// Import a `.lbprofile` file.
#[derive(Debug, Args)]
pub(crate) struct ImportArgs {
    /// The file.
    pub(crate) file: String,
    /// Password, for a file protected by one.
    #[arg(long)]
    pub(crate) password: Option<String>,
    /// Add profiles that exist here as copies (default: update them when the file is newer).
    #[arg(long)]
    pub(crate) as_copy: bool,
    /// Enable the extensions the profiles carry.
    #[arg(long)]
    pub(crate) enable_extensions: bool,
}

impl ImportArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "path": absolute(&self.file),
            "password": self.password,
            "on_conflict": if self.as_copy { "copy" } else { "update" },
            "enable_extensions": self.enable_extensions,
        });
        ("profiles.import", without_nulls(params))
    }
}
