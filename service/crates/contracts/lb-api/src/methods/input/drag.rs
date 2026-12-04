//! `input.drag`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::FilePath;
use crate::common::geometry::Point;
use crate::common::input::MouseButton;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Drags from one point to another (a selection, a slider, an element), or drops files at `to`.
    InputDrag, "input.drag", DragParams => Empty
);

/// Params of `input.drag`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DragParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Start point; ignored when dropping files.
    pub from: Point,
    /// End point.
    pub to: Point,
    /// Button held.
    #[serde(default)]
    pub button: MouseButton,
    /// Files dropped at `to` instead of dragging from `from`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<FilePath>,
    /// Natural path; the profile's behaviour by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub humanize: Option<bool>,
}
