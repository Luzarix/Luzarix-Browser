//! `tracer.snapshot`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::model::PageModel;
use crate::common::delivery::ImageResult;
use crate::common::selectors::NodeRef;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// The page model: every frame (cross-origin included), shadow trees, geometry, state and actions; or its compact
    /// text form for AI assistants. Nothing runs in the page's main world.
    TracerSnapshot, "tracer.snapshot", SnapshotParams => SnapshotResult
);

/// Params of `tracer.snapshot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// What the model contains.
    #[serde(default)]
    pub scope: SnapshotScope,
    /// Only the subtree of this node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<NodeRef>,
    /// JSON model or compact text.
    #[serde(default)]
    pub format: SnapshotFormat,
    /// Also a picture of the viewport with boxes around the actionable elements, labelled with their refs.
    #[serde(default)]
    pub marks: bool,
    /// Largest number of nodes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_nodes: Option<u32>,
}

/// What a snapshot contains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotScope {
    /// Actionable elements and their context.
    #[default]
    Interactive,
    /// Every node.
    Full,
    /// Readable text only: every text run, uncut.
    Text,
}

/// Form of a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotFormat {
    /// The `lbt/1` document.
    #[default]
    Json,
    /// Text: one line per actionable element (ref, role, name, state); with scope `text`, the page's readable text.
    Text,
}

/// Result of `tracer.snapshot`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotResult {
    /// Revision of the model; `tracer.diff` continues from it.
    pub revision: u64,
    /// The model (format `json`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<PageModel>,
    /// The text form (format `text`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The picture with labelled boxes (`marks`), one pixel to a CSS pixel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<ImageResult>,
}
