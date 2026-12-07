//! `lbctl element click` → `element.click`.

use clap::Args;
use serde_json::{Value, json};

use super::with;
use crate::commands::locator::ElementArgs;

/// Scroll the element into view, move the pointer to it and click.
#[derive(Debug, Args)]
pub(crate) struct ClickArgs {
    #[command(flatten)]
    pub(crate) element: ElementArgs,
    /// Mouse button (`left`, `right`, `middle`).
    #[arg(long)]
    pub(crate) button: Option<String>,
    /// Number of clicks (2: a double click).
    #[arg(long)]
    pub(crate) count: Option<u8>,
}

impl ClickArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "element.click",
            with(
                self.element.target(),
                json!({"button": self.button, "click_count": self.count}),
            ),
        )
    }
}
