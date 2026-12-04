//! `input.touch`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::input::TouchEvent;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// A touch or pen event (for profiles with touch points).
    InputTouch, "input.touch", TouchParams => Empty
);

/// Params of `input.touch`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TouchParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The event.
    pub event: TouchEvent,
}
