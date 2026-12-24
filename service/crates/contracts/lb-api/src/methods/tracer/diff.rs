//! `tracer.diff`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::model::ModelDiff;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Changes of the page since an earlier snapshot; `reset` when that snapshot is too old to compare with.
    TracerDiff, "tracer.diff", DiffParams => DiffResult
);

/// Params of `tracer.diff`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiffParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Revision of an earlier snapshot or diff.
    pub since: u64,
}

/// Result of `tracer.diff`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiffResult {
    /// Current revision.
    pub revision: u64,
    /// The changes.
    pub diff: ModelDiff,
}
