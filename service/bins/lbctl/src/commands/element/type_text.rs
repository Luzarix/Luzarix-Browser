//! `lbctl element type` → `element.type`.

use clap::Args;
use serde_json::{Value, json};

use super::with;
use crate::commands::locator::ElementArgs;

/// Focus the element and type text into it.
#[derive(Debug, Args)]
pub(crate) struct TypeArgs {
    #[command(flatten)]
    pub(crate) element: ElementArgs,
    /// The text.
    #[arg(long)]
    pub(crate) input: String,
    /// Clear the field first.
    #[arg(long)]
    pub(crate) clear: bool,
}

impl TypeArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "element.type",
            with(
                self.element.target(),
                json!({"text": self.input, "clear": self.clear}),
            ),
        )
    }
}
