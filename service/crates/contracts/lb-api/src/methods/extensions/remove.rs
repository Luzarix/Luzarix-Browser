//! `extensions.remove`.

use lb_profile_schema::start::ExtensionId;
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Removes an extension and its data from a profile. A stopped profile loses the extension at its next start,
    /// before any page opens; it is not listed any more at once.
    ExtensionsRemove, "extensions.remove", RemoveParams => Empty
);

/// Params of `extensions.remove`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoveParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Act on a profile created by another client.
    #[serde(default)]
    pub force: bool,
    /// The extension.
    pub extension: ExtensionId,
}
