//! `transfer.contacts.add`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::contact::Contact;
use super::identity::RecipientCode;

lb_rpc::method!(
    /// Adds or replaces a contact (by recipient code).
    TransferContactsAdd, "transfer.contacts.add", ContactAddParams => Contact
);

/// Params of `transfer.contacts.add`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContactAddParams {
    /// Name.
    #[schemars(length(min = 1, max = 128))]
    pub name: String,
    /// Recipient code.
    pub recipient_code: RecipientCode,
    /// Trusted.
    #[serde(default)]
    pub trusted: bool,
}
