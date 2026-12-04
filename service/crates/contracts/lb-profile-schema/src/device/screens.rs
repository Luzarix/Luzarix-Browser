//! Displays.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One display. Sizes and positions are CSS pixels, the values `screen.*` reports (device pixels / `dpr`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    /// Width (`screen.width`).
    #[schemars(range(min = 320, max = 16384))]
    pub width: u32,
    /// Height (`screen.height`).
    #[schemars(range(min = 240, max = 16384))]
    pub height: u32,
    /// Left edge in the virtual desktop; 0 for the primary display.
    #[serde(default)]
    pub left: i32,
    /// Top edge in the virtual desktop; 0 for the primary display.
    #[serde(default)]
    pub top: i32,
    /// Available width without the task bar or dock (`screen.availWidth`).
    #[schemars(range(min = 320, max = 16384))]
    pub avail_width: u32,
    /// Available height without the task bar, menu bar or dock (`screen.availHeight`).
    #[schemars(range(min = 240, max = 16384))]
    pub avail_height: u32,
    /// Offset of the available area from the left edge (`screen.availLeft`, relative to `left`).
    #[serde(default)]
    pub avail_left: i32,
    /// Offset of the available area from the top edge (`screen.availTop`, relative to `top`).
    #[serde(default)]
    pub avail_top: i32,
    /// Device pixel ratio (`window.devicePixelRatio`).
    #[schemars(range(min = 0.5, max = 4.0))]
    pub dpr: f64,
    /// Colour depth in bits (`screen.colorDepth`).
    #[serde(default = "default_color_depth")]
    #[schemars(extend("enum" = [24, 30, 48]))]
    pub color_depth: u8,
    /// Refresh rate in Hz.
    #[serde(default = "default_refresh_hz")]
    #[schemars(range(min = 24, max = 500))]
    pub refresh_hz: u16,
    /// Colour gamut (`color-gamut` media feature).
    #[serde(default)]
    pub gamut: ColorGamut,
    /// High dynamic range (`dynamic-range: high`).
    #[serde(default)]
    pub hdr: bool,
    /// Built-in display of a laptop (Window Management API `isInternal`).
    #[serde(default)]
    pub internal: bool,
}

fn default_color_depth() -> u8 {
    24
}

fn default_refresh_hz() -> u16 {
    60
}

/// Colour gamut of a display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ColorGamut {
    /// sRGB.
    #[default]
    Srgb,
    /// Display P3.
    P3,
    /// Rec. 2020.
    Rec2020,
}
