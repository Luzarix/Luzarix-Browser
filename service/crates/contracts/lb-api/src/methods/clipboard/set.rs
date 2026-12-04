//! `clipboard.set`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::content::ClipboardContent;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Replaces the profile's clipboard.
    ClipboardSet, "clipboard.set", ClipboardSetParams => Empty
);

/// Params of `clipboard.set`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClipboardSetParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// New content.
    pub content: ClipboardContent,
}
