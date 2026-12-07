//! `lbctl element scroll` → `element.scroll_into_view`.

use clap::Args;
use serde_json::{Value, json};

use super::with;
use crate::commands::locator::ElementArgs;

/// Scroll (with the wheel) until the element is in view.
#[derive(Debug, Args)]
pub(crate) struct ScrollArgs {
    #[command(flatten)]
    pub(crate) element: ElementArgs,
}

impl ScrollArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "element.scroll_into_view",
            with(self.element.target(), json!({})),
        )
    }
}
