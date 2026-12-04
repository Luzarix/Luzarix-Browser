//! Geometry of nodes.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A rectangle in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// Where a node is and how much of it can be seen.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NodeGeometry {
    /// Its box relative to the viewport of the main frame.
    pub viewport: Rect,
    /// Its box relative to the main document.
    pub page: Rect,
    /// Share of the box inside the viewport, 0–1.
    #[schemars(range(min = 0.0, max = 1.0))]
    pub visible_ratio: f64,
    /// Hit testing at its centre finds another element on top of it.
    #[serde(default)]
    pub occluded: bool,
}
