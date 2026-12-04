//! `input.wheel`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::input::WheelEvent;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// A wheel event (natural mode splits it into the steps of a real mouse or touchpad).
    InputWheel, "input.wheel", WheelParams => Empty
);

/// Params of `input.wheel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WheelParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The event.
    pub event: WheelEvent,
}
