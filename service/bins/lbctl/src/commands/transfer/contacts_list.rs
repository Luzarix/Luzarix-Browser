//! `lbctl transfer contacts` → `transfer.contacts.list`.

use clap::Args;
use serde_json::{Value, json};

/// Known senders and recipients.
#[derive(Debug, Args)]
pub(crate) struct ContactsListArgs {}

impl ContactsListArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("transfer.contacts.list", json!({}))
    }
}
