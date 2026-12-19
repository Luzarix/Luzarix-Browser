//! How the system draws text (ADR 0010): Windows' font smoothing and, where the user ran the ClearType tuner, its
//! contrast and gamma. Chrome reads them into every text raster, the canvas's included, so they differ between real
//! PCs exactly where canvas fingerprints differ.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The text settings of a Windows device.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TextRendering {
    /// Font smoothing.
    #[serde(default)]
    pub smoothing: Smoothing,
    /// The order of the screen's colour subpixels ClearType draws for.
    #[serde(default)]
    pub pixel_structure: PixelStructure,
    /// The ClearType tuner's choice; absent: never tuned (Skia's defaults, as on most PCs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tuned: Option<TunedText>,
}

/// Font smoothing of Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Smoothing {
    /// ClearType (subpixel).
    #[default]
    Cleartype,
    /// Standard (greyscale) smoothing.
    Standard,
    /// No smoothing.
    Off,
}

/// The subpixel order of a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PixelStructure {
    /// Red, green, blue.
    #[default]
    Rgb,
    /// Blue, green, red.
    Bgr,
    /// No subpixel order (greyscale ClearType).
    Flat,
}

/// DirectWrite's rendering parameters the ClearType tuner leaves in the registry.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TunedText {
    /// Enhanced contrast, 0 to 1.
    #[schemars(range(min = 0.0, max = 1.0))]
    pub contrast: f64,
    /// Gamma, 1.0 to 2.2.
    #[schemars(range(min = 1.0, max = 2.2))]
    pub gamma: f64,
}
