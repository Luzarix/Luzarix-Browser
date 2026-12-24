//! `extensions.update`.

use lb_profile_schema::start::ExtensionId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::list::ExtensionInfo;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Switches an installed extension on or off, pins its button to the toolbar or puts it back into the menu.
    ExtensionsUpdate, "extensions.update", ExtensionUpdateParams => ExtensionInfo
);

/// Params of `extensions.update`: what is not given stays as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtensionUpdateParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Act on a profile created by another client.
    #[serde(default)]
    pub force: bool,
    /// The extension.
    pub extension: ExtensionId,
    /// On or off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// On the toolbar, or in the extensions menu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
}
