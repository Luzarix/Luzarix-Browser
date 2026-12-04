//! `engines.check_updates`.

use lb_profile_schema::{EngineVersion, Timestamp};
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Asks the release channel for a newer engine.
    EnginesCheckUpdates, "engines.check_updates", Empty => EngineUpdates
);

/// Result of `engines.check_updates`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineUpdates {
    /// Newest installed release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed: Option<EngineVersion>,
    /// Newest published release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available: Option<EngineVersion>,
    /// When the channel was asked.
    pub checked_at: Timestamp,
}
