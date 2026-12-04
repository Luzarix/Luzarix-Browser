//! `pages.list`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::PageInfo;
use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// Pages of a running profile, in tab order.
    PagesList, "pages.list", ProfileTarget => PageList
);

/// Result of `pages.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageList {
    /// The pages.
    pub pages: Vec<PageInfo>,
}
