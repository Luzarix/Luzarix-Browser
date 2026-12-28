//! `lbctl folders color` → `folders.set_color`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Give a folder a colour mark, or take it away.
#[derive(Debug, Args)]
pub(crate) struct ColorArgs {
    /// The folder.
    pub(crate) folder: String,
    /// gray, red, orange, yellow, green, teal, blue, purple or pink; left out: none.
    pub(crate) color: Option<String>,
}

impl ColorArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "folders.set_color",
            without_nulls(json!({"folder": self.folder, "color": self.color})),
        )
    }
}
