//! `input.move_to`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Moves the pointer to a point along a natural path (or straight when `humanize` is false).
    InputMoveTo, "input.move_to", MoveToParams => Empty
);

/// Params of `input.move_to`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveToParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Viewport x.
    pub x: f64,
    /// Viewport y.
    pub y: f64,
    /// Natural path; the profile's behaviour by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub humanize: Option<bool>,
}
