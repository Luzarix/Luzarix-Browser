//! How far an installed release has come: the share of the profiles it reaches, or that it was taken back.

use lb_profile_schema::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How many profiles a release has reached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineRollout {
    /// The part of the profiles that may take it now, in per cent. 100 for the oldest installed release too: it takes
    /// every profile that no newer one has reached.
    #[schemars(range(max = 100))]
    pub percent: u8,
    /// When it reaches every profile; absent once it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub everybody_at: Option<Timestamp>,
}

/// A release that was taken back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineWithdrawal {
    /// Why, in English.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}
