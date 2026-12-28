//! Events of folders.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `folders.changed`: folders were made, renamed, coloured or removed, by themselves or with a profile (`folders.list`
/// has the list as it is now).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FoldersChanged {
    /// Client whose call caused it; absent when the service itself did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}
lb_rpc::event!(FoldersChanged, "folders.changed");
