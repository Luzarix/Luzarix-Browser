//! `element.screenshot`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::{Delivery, ImageFormat, ImageResult};
use crate::common::selectors::{ElementLocator, PageId, ProfileSelector};

lb_rpc::method!(
    /// An image of the element.
    ElementScreenshot, "element.screenshot", ElementScreenshotParams => ImageResult
);

/// Params of `element.screenshot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ElementScreenshotParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The element.
    pub element: ElementLocator,
    /// Format.
    #[serde(default)]
    pub format: ImageFormat,
    /// Inline or to a file.
    #[serde(default)]
    pub to: Delivery,
}
