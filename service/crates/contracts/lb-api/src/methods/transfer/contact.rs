//! A known sender or recipient.

use lb_profile_schema::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::identity::RecipientCode;

/// A contact of profile transfer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    /// Name given by the user.
    #[schemars(length(min = 1, max = 128))]
    pub name: String,
    /// Recipient code.
    pub recipient_code: RecipientCode,
    /// Files signed by this contact are shown as trusted.
    pub trusted: bool,
    /// When it was added.
    pub added_at: Timestamp,
}
