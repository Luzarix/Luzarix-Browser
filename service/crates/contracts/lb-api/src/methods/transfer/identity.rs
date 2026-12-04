//! `transfer.identity`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// This manager's recipient code: others encrypt transfer files to it.
    TransferIdentity, "transfer.identity", Empty => TransferIdentityInfo
);

/// Result of `transfer.identity`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TransferIdentityInfo {
    /// Recipient code to give to senders.
    pub recipient_code: RecipientCode,
    /// Short fingerprint of the signing key, for comparing by another channel.
    pub key_fingerprint: String,
}

/// A recipient code: `lbr1` followed by the public transfer key in lowercase Bech32.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct RecipientCode(
    #[schemars(regex(pattern = r"^lbr1[02-9ac-hj-np-z]{20,200}$"))] pub String,
);
