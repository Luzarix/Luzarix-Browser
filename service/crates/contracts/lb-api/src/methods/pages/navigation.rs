//! Results and params shared by the navigation methods.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::PageInfo;
use crate::common::selectors::{PageId, ProfileSelector};
use crate::common::wait::WaitUntil;

/// Result of a navigation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NavigationResult {
    /// The page after the navigation.
    pub page: PageInfo,
    /// HTTP status of the main document, when there was a response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
}

/// Params of `pages.back` and `pages.forward`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// When the navigation counts as done.
    #[serde(default)]
    pub wait: WaitUntil,
    /// Time limit (30 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}
