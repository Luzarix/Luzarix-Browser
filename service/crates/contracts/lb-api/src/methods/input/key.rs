//! `input.key`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::input::KeyEvent;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// A key event through the profile's keyboard layout.
    InputKey, "input.key", KeyParams => Empty
);

/// Params of `input.key`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeyParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The event.
    pub event: KeyEvent,
}
