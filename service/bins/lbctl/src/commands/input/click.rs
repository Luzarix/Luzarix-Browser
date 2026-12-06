//! `lbctl input click` → `input.mouse`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Click at a point (after a natural move unless `--raw`).
#[derive(Debug, Args)]
pub(crate) struct ClickArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Viewport x in CSS pixels.
    pub(crate) x: f64,
    /// Viewport y in CSS pixels.
    pub(crate) y: f64,
    /// Button (`left`, `right`, `middle`).
    #[arg(long)]
    pub(crate) button: Option<String>,
    /// 2 for a double click.
    #[arg(long)]
    pub(crate) count: Option<u8>,
    /// No movement before the press.
    #[arg(long)]
    pub(crate) raw: bool,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl ClickArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "raw": self.raw,
            "event": {"action": "click", "x": self.x, "y": self.y, "button": self.button, "click_count": self.count},
        });
        ("input.mouse", without_nulls(params))
    }
}
