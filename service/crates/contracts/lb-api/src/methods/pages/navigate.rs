//! `pages.navigate`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::navigation::NavigationResult;
use crate::common::selectors::{PageId, ProfileSelector};
use crate::common::wait::WaitUntil;

lb_rpc::method!(
    /// Loads a URL in a page; `navigation_failed` when it cannot be loaded.
    PagesNavigate, "pages.navigate", NavigateParams => NavigationResult
);

/// Params of `pages.navigate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NavigateParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// URL.
    #[schemars(length(min = 1, max = 65536))]
    pub url: String,
    /// Referrer to send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referrer: Option<String>,
    /// When the navigation counts as done.
    #[serde(default)]
    pub wait: WaitUntil,
    /// Time limit (30 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}
