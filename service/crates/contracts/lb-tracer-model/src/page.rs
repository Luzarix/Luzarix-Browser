//! A page: its frames and nodes at one revision.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::frame::Frame;
use crate::node::Node;

/// The model of a page at one revision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageModel {
    /// Format tag, always `"lbt/1"`.
    pub schema: TracerFormat,
    /// URL of the main frame.
    pub url: String,
    /// Title.
    pub title: String,
    /// Revision; grows with every change of the model; `tracer.diff` continues from it.
    pub revision: u64,
    /// The viewport.
    pub viewport: Viewport,
    /// Scroll position and document size of the main frame.
    pub scroll: Scroll,
    /// Frames in document order; the first is the main frame (`0`).
    pub frames: Vec<Frame>,
    /// Nodes in document order, frame by frame.
    pub nodes: Vec<Node>,
    /// The model was cut at `max_nodes` or by the time budget; ask again with a `root` for the rest.
    #[serde(default)]
    pub truncated: bool,
}

/// Format tag of a page model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum TracerFormat {
    /// `lbt/1`.
    #[default]
    #[serde(rename = "lbt/1")]
    Lbt1,
}

/// The viewport in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Viewport {
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
    /// Device pixel ratio.
    pub dpr: f64,
}

/// Scroll position and document size in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scroll {
    /// Horizontal scroll.
    pub x: f64,
    /// Vertical scroll.
    pub y: f64,
    /// Document width.
    pub width: f64,
    /// Document height.
    pub height: f64,
}
