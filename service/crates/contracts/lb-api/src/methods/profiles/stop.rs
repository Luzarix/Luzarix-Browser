//! `profiles.stop`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::ProfileInfo;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Stops a profile cleanly (cookies and storage flushed, session kept); killed after `timeout_ms`. Returns once
    /// `stopped`.
    ProfilesStop, "profiles.stop", ProfileStopParams => ProfileInfo
);

/// Params of `profiles.stop`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileStopParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Act on a profile created by another client.
    #[serde(default)]
    pub force: bool,
    /// Time for a clean stop (30 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1000, max = 600_000))]
    pub timeout_ms: Option<u32>,
}
