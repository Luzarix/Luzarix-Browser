//! `engines.list`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::EngineInfo;

lb_rpc::method!(
    /// Installed engines, newest first: how many profiles each has reached, and which ones were taken back.
    EnginesList, "engines.list", Empty => EngineList
);

/// Result of `engines.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineList {
    /// Installed engines.
    pub engines: Vec<EngineInfo>,
}
