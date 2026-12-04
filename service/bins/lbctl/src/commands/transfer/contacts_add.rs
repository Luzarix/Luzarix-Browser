//! `lbctl transfer add-contact` → `transfer.contacts.add`.

use clap::Args;
use serde_json::{Value, json};

/// Add or replace a contact.
#[derive(Debug, Args)]
pub(crate) struct ContactsAddArgs {
    /// Name.
    pub(crate) name: String,
    /// Recipient code (`lbr1…`).
    pub(crate) recipient_code: String,
    /// Files signed by this contact are shown as trusted.
    #[arg(long)]
    pub(crate) trusted: bool,
}

impl ContactsAddArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({"name": self.name, "recipient_code": self.recipient_code, "trusted": self.trusted});
        ("transfer.contacts.add", params)
    }
}
