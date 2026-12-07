//! `lbctl element hover` → `element.hover`.

use clap::Args;
use serde_json::{Value, json};

use super::with;
use crate::commands::locator::ElementArgs;

/// Move the pointer onto the element.
#[derive(Debug, Args)]
pub(crate) struct HoverArgs {
    #[command(flatten)]
    pub(crate) element: ElementArgs,
}

impl HoverArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("element.hover", with(self.element.target(), json!({})))
    }
}
