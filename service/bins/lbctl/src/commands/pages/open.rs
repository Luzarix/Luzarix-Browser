//! `lbctl pages open` → `pages.open`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Open a page.
#[derive(Debug, Args)]
pub(crate) struct OpenArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Address to load.
    pub(crate) url: Option<String>,
    /// Keep the current page active.
    #[arg(long)]
    pub(crate) background: bool,
    /// Wait until (`load`, `domcontentloaded`, `networkidle`, `none`).
    #[arg(long)]
    pub(crate) wait: Option<String>,
}

impl OpenArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "url": self.url,
            "background": self.background,
            "wait": self.wait,
        });
        ("pages.open", without_nulls(params))
    }
}
