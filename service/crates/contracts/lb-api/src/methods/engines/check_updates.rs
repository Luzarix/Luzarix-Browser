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
    /// Newest installed release that was not withdrawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed: Option<EngineVersion>,
    /// Its Luzarix build number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_build: Option<u32>,
    /// Newest published release that was not withdrawn and that this service may install.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available: Option<EngineVersion>,
    /// Its Luzarix build number: a higher one of the same version is an update too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_build: Option<u32>,
    /// When the channel was asked.
    pub checked_at: Timestamp,
}
