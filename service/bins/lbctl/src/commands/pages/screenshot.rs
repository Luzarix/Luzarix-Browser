//! `lbctl pages screenshot` → `pages.screenshot`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::{absolute, without_nulls};

/// Take a screenshot.
#[derive(Debug, Args)]
pub(crate) struct ScreenshotArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
    /// The whole document instead of the viewport, without a resize or a scroll.
    #[arg(long)]
    pub(crate) full_page: bool,
    /// Image format (`png`, `jpeg`, `webp`).
    #[arg(long)]
    pub(crate) format: Option<String>,
    /// Write the image to this file instead of printing base64.
    #[arg(long)]
    pub(crate) file: Option<String>,
}

impl ScreenshotArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "full_page": self.full_page,
            "format": self.format,
            "to": self.file.as_deref().map(|file| json!({"file": absolute(file)})),
        });
        ("pages.screenshot", without_nulls(params))
    }
}
