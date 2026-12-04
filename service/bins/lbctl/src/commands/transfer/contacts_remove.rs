//! `lbctl transfer remove-contact` → `transfer.contacts.remove`.

use clap::Args;
use serde_json::{Value, json};

/// Remove a contact.
#[derive(Debug, Args)]
pub(crate) struct ContactsRemoveArgs {
    /// Recipient code (`lbr1…`).
    pub(crate) recipient_code: String,
}

impl ContactsRemoveArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "transfer.contacts.remove",
            json!({"recipient_code": self.recipient_code}),
        )
    }
}
