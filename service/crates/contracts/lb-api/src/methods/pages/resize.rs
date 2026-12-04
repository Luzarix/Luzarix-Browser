//! `pages.resize`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Resizes the page's window (as a user would); the size stays within the available area of its display.
    PagesResize, "pages.resize", ResizeParams => WindowBounds
);

/// Params of `pages.resize`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResizeParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Outer width in CSS pixels.
    #[schemars(range(min = 320, max = 16384))]
    pub width: u32,
    /// Outer height in CSS pixels.
    #[schemars(range(min = 240, max = 16384))]
    pub height: u32,
}

/// Sizes of a window after a resize.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WindowBounds {
    /// Outer width.
    pub width: u32,
    /// Outer height.
    pub height: u32,
    /// Viewport width.
    pub inner_width: u32,
    /// Viewport height.
    pub inner_height: u32,
}
