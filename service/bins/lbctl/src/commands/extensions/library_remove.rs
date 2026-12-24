//! `lbctl extensions library-remove` → `extensions.library.remove`.

use clap::Args;
use serde_json::{Value, json};

/// Forget a package; profiles keep their extensions.
#[derive(Debug, Args)]
pub(crate) struct LibraryRemoveArgs {
    /// Package id.
    pub(crate) package: String,
}

impl LibraryRemoveArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "extensions.library.remove",
            json!({"package": self.package}),
        )
    }
}
