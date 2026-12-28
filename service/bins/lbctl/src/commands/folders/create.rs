//! `lbctl folders create` → `folders.create`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Make a folder.
#[derive(Debug, Args)]
pub(crate) struct CreateArgs {
    /// Its name.
    pub(crate) name: String,
    /// Colour mark: gray, red, orange, yellow, green, teal, blue, purple or pink.
    #[arg(long)]
    pub(crate) color: Option<String>,
}

impl CreateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "folders.create",
            without_nulls(json!({"name": self.name, "color": self.color})),
        )
    }
}
