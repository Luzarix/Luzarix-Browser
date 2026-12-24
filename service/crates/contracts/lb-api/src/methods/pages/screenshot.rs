//! `pages.screenshot`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::{Delivery, ImageFormat, ImageResult};
use crate::common::geometry::Rect;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// An image of the page from its window's own frames (no extra rendering a page could notice).
    PagesScreenshot, "pages.screenshot", ScreenshotParams => ImageResult
);

/// Params of `pages.screenshot`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenshotParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The whole document instead of the viewport, without a resize or a scroll.
    #[serde(default)]
    pub full_page: bool,
    /// Only this part of the viewport.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<Rect>,
    /// Format.
    #[serde(default)]
    pub format: ImageFormat,
    /// JPEG or WebP quality.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 100))]
    pub quality: Option<u8>,
    /// Inline or to a file.
    #[serde(default)]
    pub to: Delivery,
}
