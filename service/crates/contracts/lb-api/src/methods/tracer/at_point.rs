//! `tracer.at_point`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::model::ModelNode;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// The topmost node at a viewport point (by hit testing, through frames).
    TracerAtPoint, "tracer.at_point", AtPointParams => NodeAtPoint
);

/// Params of `tracer.at_point`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AtPointParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Viewport x.
    pub x: f64,
    /// Viewport y.
    pub y: f64,
}

/// Result of `tracer.at_point`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NodeAtPoint {
    /// The node; absent outside the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<ModelNode>,
}
