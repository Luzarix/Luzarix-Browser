//! `pages.reload`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::navigation::NavigationResult;
use crate::common::selectors::{PageId, ProfileSelector};
use crate::common::wait::WaitUntil;

lb_rpc::method!(
    /// Reloads a page.
    PagesReload, "pages.reload", ReloadParams => NavigationResult
);

/// Params of `pages.reload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReloadParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Bypass the cache.
    #[serde(default)]
    pub ignore_cache: bool,
    /// When the load counts as done.
    #[serde(default)]
    pub wait: WaitUntil,
    /// Time limit (30 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}
