//! `lbctl pages resize` → `pages.resize`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Resize the window (outer size in CSS pixels).
#[derive(Debug, Args)]
pub(crate) struct ResizeArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Outer width.
    pub(crate) width: u32,
    /// Outer height.
    pub(crate) height: u32,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl ResizeArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "width": self.width,
            "height": self.height,
            "page": self.page,
        });
        ("pages.resize", without_nulls(params))
    }
}
