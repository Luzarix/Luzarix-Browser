//! `lbctl element screenshot` → `element.screenshot`.

use clap::Args;
use serde_json::{Value, json};

use super::with;
use crate::commands::absolute;
use crate::commands::locator::ElementArgs;

/// An image of the element.
#[derive(Debug, Args)]
pub(crate) struct ScreenshotArgs {
    #[command(flatten)]
    pub(crate) element: ElementArgs,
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
        (
            "element.screenshot",
            with(
                self.element.target(),
                json!({"format": self.format, "to": self.file.as_deref().map(|file| json!({"file": absolute(file)}))}),
            ),
        )
    }
}
