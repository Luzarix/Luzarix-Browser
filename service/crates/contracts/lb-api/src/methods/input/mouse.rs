//! `input.mouse`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::input::MouseEvent;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// A mouse event. Before a press the pointer moves to the point (natural mode), unless `raw`.
    InputMouse, "input.mouse", MouseParams => Empty
);

/// Params of `input.mouse`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MouseParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The event.
    pub event: MouseEvent,
    /// No movement before a press.
    #[serde(default)]
    pub raw: bool,
}
