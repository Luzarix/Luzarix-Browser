//! `pages.open`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::PageInfo;
use crate::common::selectors::ProfileSelector;
use crate::common::wait::WaitUntil;

lb_rpc::method!(
    /// Opens a tab; with a URL, waits as `wait` says.
    PagesOpen, "pages.open", PageOpenParams => PageInfo
);

/// Params of `pages.open`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageOpenParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// URL to load; a blank tab without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Open without making it active.
    #[serde(default)]
    pub background: bool,
    /// When the load counts as done.
    #[serde(default)]
    pub wait: WaitUntil,
    /// Time limit (30 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}
