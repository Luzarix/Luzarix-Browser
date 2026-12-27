//! An installed engine.

use lb_profile_schema::{EngineVersion, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::rollout::{EngineRollout, EngineWithdrawal};

/// An installed engine build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineInfo {
    /// Its Chromium version.
    pub version: EngineVersion,
    /// Luzarix build number of a release (`158.0.8127.107-lb2` is build 2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<u32>,
    /// Release or local development build.
    pub channel: EngineChannel,
    /// When it was installed.
    pub installed_at: Timestamp,
    /// Size on disk.
    pub size_bytes: u64,
    /// Profiles running on it now.
    pub running_profiles: u32,
    /// How many profiles a release has reached; absent for a withdrawn release and a development build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollout: Option<EngineRollout>,
    /// Set when the release was taken back: no profile moves to it any more, and those that ran on it move to a newer
    /// one at their next start, or stay when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<EngineWithdrawal>,
}

/// Where an engine build comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EngineChannel {
    /// A signed release.
    #[default]
    Release,
    /// The local development build.
    Dev,
}
