//! `lbctl pages navigate` → `pages.navigate`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Load an address in a page.
#[derive(Debug, Args)]
pub(crate) struct NavigateArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Address to load.
    pub(crate) url: String,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
    /// Referrer.
    #[arg(long)]
    pub(crate) referrer: Option<String>,
    /// Wait until (`load`, `domcontentloaded`, `networkidle`, `none`).
    #[arg(long)]
    pub(crate) wait: Option<String>,
}

impl NavigateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "url": self.url,
            "page": self.page,
            "referrer": self.referrer,
            "wait": self.wait,
        });
        ("pages.navigate", without_nulls(params))
    }
}
