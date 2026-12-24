//! The engine's part of dropping files on a page: the pointer comes into the page's window with them, as from a file
//! manager. The mouse events of `input.schedule` drag them on, the release of the left button drops them.

use lb_api::common::delivery::FilePath;
use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Brings files into a page's window, the left button held; `conflict` while something else is dragged.
    InputCarry, "input.carry", CarryParams => Empty
);

/// Params of `input.carry`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CarryParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The files.
    #[schemars(length(min = 1))]
    pub files: Vec<FilePath>,
    /// Viewport x where the pointer comes in.
    pub x: f64,
    /// Viewport y where the pointer comes in.
    pub y: f64,
}
