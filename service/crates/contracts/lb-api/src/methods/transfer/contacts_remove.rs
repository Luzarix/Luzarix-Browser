//! `transfer.contacts.remove`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::identity::RecipientCode;

lb_rpc::method!(
    /// Removes a contact.
    TransferContactsRemove, "transfer.contacts.remove", ContactRemoveParams => Empty
);

/// Params of `transfer.contacts.remove`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContactRemoveParams {
    /// Recipient code of the contact.
    pub recipient_code: RecipientCode,
}
