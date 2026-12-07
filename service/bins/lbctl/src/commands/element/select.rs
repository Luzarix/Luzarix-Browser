//! `lbctl element select` → `element.select`.

use clap::Args;
use serde_json::{Value, json};

use super::with;
use crate::commands::locator::ElementArgs;

/// Choose options of a `<select>` by value or label.
#[derive(Debug, Args)]
pub(crate) struct SelectArgs {
    #[command(flatten)]
    pub(crate) element: ElementArgs,
    /// Values or labels to choose.
    #[arg(long = "value", required = true)]
    pub(crate) values: Vec<String>,
}

impl SelectArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "element.select",
            with(self.element.target(), json!({"values": self.values})),
        )
    }
}
