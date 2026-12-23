//! The engine's part of `tracer.snapshot` with `marks`: a picture of the viewport with labelled boxes over it. The
//! service names the boxes, out of the page model; the page itself has none.

use lb_api::common::delivery::{Delivery, ImageFormat, ImageResult};
use lb_api::common::geometry::Rect;
use lb_api::common::selectors::{PageId, ProfileSelector};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// The viewport's picture, one pixel to a CSS pixel, with labelled boxes drawn over it.
    PagesMarked, "pages.marked", MarkedParams => ImageResult
);

/// Params of `pages.marked`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarkedParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The boxes.
    pub marks: Vec<PageMark>,
    /// Format.
    #[serde(default)]
    pub format: ImageFormat,
    /// Inline or to a file.
    #[serde(default)]
    pub to: Delivery,
}

/// One box of a marked picture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageMark {
    /// What is written at the box.
    pub label: String,
    /// Where it is in the viewport.
    #[serde(rename = "box")]
    pub place: Rect,
}
