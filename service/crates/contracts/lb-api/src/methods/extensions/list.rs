//! `extensions.list`.

use lb_profile_schema::start::ExtensionId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// Installed extensions of a profile, running or stopped. What belongs to the browser itself is not listed.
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
    /// On.
    pub enabled: bool,
    /// Its button is on the toolbar, not only in the extensions menu.
    #[serde(default)]
    pub pinned: bool,
    /// Every Google Chrome has it, and pages can ask for it: a profile without it stands out.
    #[serde(default)]
    pub in_every_chrome: bool,
    /// Icon as a `data:` URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}
