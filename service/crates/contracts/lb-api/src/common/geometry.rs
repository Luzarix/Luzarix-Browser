//! Points, sizes and rectangles in CSS pixels of the page's viewport.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use lb_tracer_model::Rect;

/// A point in the viewport.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Point {
    /// Distance from the left edge.
    pub x: f64,
    /// Distance from the top edge.
    pub y: f64,
}

/// A size in whole pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Size {
    /// Width.
    #[schemars(range(min = 1, max = 16384))]
    pub width: u32,
    /// Height.
    #[schemars(range(min = 1, max = 16384))]
    pub height: u32,
}
