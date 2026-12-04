//! `tracer.query`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::model::{ModelNode, ModelQuery};
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Nodes matching a query, in document order, through every frame and shadow tree.
    TracerQuery, "tracer.query", QueryParams => QueryResult
);

/// Params of `tracer.query`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QueryParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The query.
    pub query: ModelQuery,
    /// Largest number of nodes (100 by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 10000))]
    pub limit: Option<u32>,
}

/// Result of `tracer.query`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QueryResult {
    /// Matching nodes.
    pub nodes: Vec<ModelNode>,
}
