//! `transfer.contacts.list`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::contact::Contact;

lb_rpc::method!(
    /// Known senders and recipients.
    TransferContactsList, "transfer.contacts.list", Empty => ContactList
);

/// Result of `transfer.contacts.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContactList {
    /// The contacts.
    pub contacts: Vec<Contact>,
}
