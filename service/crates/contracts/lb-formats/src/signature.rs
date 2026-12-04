//! Ed25519 signatures of manifests.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An Ed25519 signature of a JSON document.
///
/// The signed bytes are the document without its `signature` member, serialised canonically: UTF-8, object members
/// sorted by name, no insignificant whitespace, numbers as integers (RFC 8785 for the subset these formats use).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Signature {
    /// Always `ed25519`.
    pub algorithm: SignatureAlgorithm,
    /// The signer's public key, 32 bytes, base64.
    #[schemars(regex(pattern = r"^[A-Za-z0-9+/]{43}=$"))]
    pub public_key: String,
    /// The signature, 64 bytes, base64.
    #[schemars(regex(pattern = r"^[A-Za-z0-9+/]{86}==$"))]
    pub value: String,
}

/// Signature algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SignatureAlgorithm {
    /// Ed25519 (RFC 8032).
    #[default]
    Ed25519,
}
