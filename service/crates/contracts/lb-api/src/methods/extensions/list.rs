//! `extensions.list`.

use lb_profile_schema::start::ExtensionId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// Installed extensions of a profile.
    ExtensionsList, "extensions.list", ProfileTarget => ExtensionList
);

/// Result of `extensions.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtensionList {
    /// The extensions.
    pub extensions: Vec<ExtensionInfo>,
}

/// An installed extension.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtensionInfo {
    /// Id.
    pub id: ExtensionId,
    /// Name.
    pub name: String,
    /// Version.
    pub version: String,
    /// Enabled.
    pub enabled: bool,
}
