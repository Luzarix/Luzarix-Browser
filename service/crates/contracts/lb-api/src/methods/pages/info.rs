//! A page of a running profile.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{PageId, ProfileSelector};

/// A page (tab).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageInfo {
    /// Id.
    pub id: PageId,
    /// Current URL.
    pub url: String,
    /// Title.
    pub title: String,
    /// The active tab of its window.
    pub active: bool,
    /// Loading now.
    pub loading: bool,
    /// The page that opened it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opener: Option<PageId>,
}

/// Params that name one page explicitly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageRef {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page.
    pub page: PageId,
}
