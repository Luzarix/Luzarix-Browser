//! The version tag and the identifiers of a JSON-RPC message.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The `jsonrpc` member, always `"2.0"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum JsonRpcVersion {
    /// JSON-RPC 2.0.
    #[default]
    #[serde(rename = "2.0")]
    Spec20,
}

/// Id of a request, chosen by the caller and echoed in the response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Id {
    /// A number.
    Number(i64),
    /// A string of up to 128 characters.
    Text(#[schemars(length(max = 128))] String),
}

/// Correlation id of one operation across the client, the service, the engine and their logs. With it a retry of the
/// same operation is answered once.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct RequestId(#[schemars(regex(pattern = r"^[A-Za-z0-9._:-]{1,64}$"))] pub String);
