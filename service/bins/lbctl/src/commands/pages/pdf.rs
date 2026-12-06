//! `lbctl pages pdf` → `pages.pdf`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::{absolute, without_nulls};

/// Print a page to PDF.
#[derive(Debug, Args)]
pub(crate) struct PdfArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
    /// Landscape orientation.
    #[arg(long)]
    pub(crate) landscape: bool,
    /// Write the PDF to this file instead of printing base64.
    #[arg(long)]
    pub(crate) file: Option<String>,
}

impl PdfArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "landscape": self.landscape,
            "to": self.file.as_deref().map(|file| json!({"file": absolute(file)})),
        });
        ("pages.pdf", without_nulls(params))
    }
}
