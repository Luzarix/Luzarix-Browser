//! `engines.remove`.

use lb_profile_schema::EngineVersion;
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::EngineChannel;

lb_rpc::method!(
    /// Removes an installed engine; `conflict` while profiles run on it.
    EnginesRemove, "engines.remove", EngineRemoveParams => Empty
);

/// Params of `engines.remove`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineRemoveParams {
    /// The version.
    pub version: EngineVersion,
    /// Release or development build.
    #[serde(default)]
    pub channel: EngineChannel,
}
