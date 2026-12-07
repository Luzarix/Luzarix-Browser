//! `lbctl element upload` → `element.upload`.

use clap::Args;
use serde_json::{Value, json};

use super::with;
use crate::commands::absolute;
use crate::commands::locator::ElementArgs;

/// Set the files of an `<input type=file>`.
#[derive(Debug, Args)]
pub(crate) struct UploadArgs {
    #[command(flatten)]
    pub(crate) element: ElementArgs,
    /// Files to choose.
    #[arg(long = "file", required = true)]
    pub(crate) files: Vec<String>,
}

impl UploadArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "element.upload",
            with(
                self.element.target(),
                json!({"files": self.files.iter().map(|f| absolute(f)).collect::<Vec<_>>()}),
            ),
        )
    }
}
