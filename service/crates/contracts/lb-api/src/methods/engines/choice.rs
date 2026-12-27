//! Choosing an engine.

use lb_profile_schema::EngineVersion;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An engine: `"latest"` (the newest installed release that has reached the profile, see `engine_pace` of the
/// settings), `"dev"` (the local development build) or a version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum EngineChoice {
    /// `"latest"` or `"dev"`.
    Alias(EngineAlias),
    /// An installed release.
    Version(EngineVersion),
}

impl Default for EngineChoice {
    fn default() -> Self {
        Self::Alias(EngineAlias::Latest)
    }
}

/// Named engines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EngineAlias {
    /// The newest installed release that has reached the profile.
    #[default]
    Latest,
    /// The local development build.
    Dev,
}
