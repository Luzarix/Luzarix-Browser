//! An installed engine.

use lb_profile_schema::{EngineVersion, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An installed engine build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineInfo {
    /// Its Chromium version.
    pub version: EngineVersion,
    /// Release or local development build.
    pub channel: EngineChannel,
    /// When it was installed.
    pub installed_at: Timestamp,
    /// Size on disk.
    pub size_bytes: u64,
    /// Profiles running on it now.
    pub running_profiles: u32,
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
