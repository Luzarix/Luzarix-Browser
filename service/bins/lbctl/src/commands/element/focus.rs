//! `lbctl element focus` → `element.focus`.

use clap::Args;
use serde_json::{Value, json};

use super::with;
use crate::commands::locator::ElementArgs;

/// Give the element keyboard focus.
#[derive(Debug, Args)]
pub(crate) struct FocusArgs {
    #[command(flatten)]
    pub(crate) element: ElementArgs,
}

impl FocusArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("element.focus", with(self.element.target(), json!({})))
    }
}
