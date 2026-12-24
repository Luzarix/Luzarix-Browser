//! The engine's part of acting on elements: where an element is and how a press reaches it, and the page's file
//! dialog. The service makes `element.*` of `lba/1` from these, the page model and native input.

use lb_api::common::delivery::FilePath;
use lb_api::common::geometry::Rect;
use lb_api::common::selectors::{ElementTarget, PageId, ProfileSelector};
use lb_tracer_model::node::Node;
use lb_tracer_model::page::Viewport;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Where an element is now and how it can be acted on; `not_found` when nothing matches.
    ElementLocate, "element.locate", ElementTarget => Located
);

/// Result of `element.locate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Located {
    /// The element (without selectors).
    pub node: Node,
    /// The page's viewport.
    pub viewport: Viewport,
    /// Where a press reaches it; absent when it is out of view, covered or has no box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press: Option<PressSpot>,
    /// The visible box of the innermost scroller or frame around it; absent when only the page scrolls it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroller: Option<Rect>,
    /// What a `<select>` offers, in document order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<ListOption>,
}

/// A point of the viewport where a press reaches the element.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PressSpot {
    /// Viewport x.
    pub x: f64,
    /// Viewport y.
    pub y: f64,
    /// A press anywhere in this box around the point reaches it too; without a size only the point is sure.
    pub area: Rect,
}

/// An option of a `<select>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListOption {
    /// Its value.
    pub value: String,
    /// What the list shows.
    pub label: String,
    /// Chosen now.
    pub selected: bool,
    /// Cannot be chosen.
    pub disabled: bool,
}

lb_rpc::method!(
    /// Gives files to the file dialog the page has open, or opens within `wait_ms`.
    ElementFiles, "element.files", FilesParams => FilesGiven
);

/// Params of `element.files`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilesParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The files, as if chosen in the dialog.
    #[schemars(length(min = 1))]
    pub files: Vec<FilePath>,
    /// How long to wait for a dialog; not at all without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_ms: Option<u32>,
    /// How long the dialog stays open before the files are chosen, as a person needs time to find them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choosing_ms: Option<u32>,
}

/// Result of `element.files`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilesGiven {
    /// There was a dialog and it took the files.
    pub answered: bool,
}
