//! `pages.pdf`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::{BlobResult, Delivery};
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Prints the page to PDF.
    PagesPdf, "pages.pdf", PdfParams => BlobResult
);

/// Params of `pages.pdf`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PdfParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Landscape orientation.
    #[serde(default)]
    pub landscape: bool,
    /// Print backgrounds.
    #[serde(default)]
    pub print_background: bool,
    /// Scale 0.1–2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0.1, max = 2.0))]
    pub scale: Option<f64>,
    /// Paper width in inches (8.5 by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper_width_in: Option<f64>,
    /// Paper height in inches (11 by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper_height_in: Option<f64>,
    /// Inline or to a file.
    #[serde(default)]
    pub to: Delivery,
}
