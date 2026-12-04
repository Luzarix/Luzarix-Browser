//! `element.upload`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::FilePath;
use crate::common::selectors::{ElementLocator, PageId, ProfileSelector};

lb_rpc::method!(
    /// Sets the files of an `<input type=file>` (as if chosen in the file dialog).
    ElementUpload, "element.upload", UploadParams => Empty
);

/// Params of `element.upload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UploadParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The element.
    pub element: ElementLocator,
    /// Files on the computer of the service.
    #[schemars(length(min = 1, max = 100))]
    pub files: Vec<FilePath>,
}
