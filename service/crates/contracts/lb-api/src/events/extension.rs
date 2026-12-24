//! Events of a profile's extensions.

use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `extensions.changed`: an extension was installed, removed, switched on or off, or pinned: by a call, or by the user
/// in the profile's own window. `extensions.list` tells the rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtensionsChanged {
    /// The profile.
    pub profile: ProfileId,
    /// The extensions that are on now.
    pub enabled: Vec<ExtensionId>,
}
lb_rpc::event!(ExtensionsChanged, "extensions.changed");
