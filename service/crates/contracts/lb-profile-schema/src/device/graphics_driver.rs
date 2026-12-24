//! What the user set in the graphics driver's control panel for every program (ADR 0012). The driver applies it below
//! the browser, so real PCs with one GPU draw some WebGL and canvas pictures differently, and no page is told why.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The settings of the graphics driver that change what Chrome draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GraphicsDriver {
    /// Anisotropic filtering the driver forces on every program (NVIDIA's "Manage 3D settings"; its "Balanced" and
    /// "Quality" image settings choose `x4` and `x8`).
    pub anisotropic_filtering: AnisotropicFiltering,
}

/// A level of anisotropic filtering, as the control panel offers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AnisotropicFiltering {
    /// 2x.
    X2,
    /// 4x.
    X4,
    /// 8x.
    X8,
    /// 16x.
    X16,
}

impl AnisotropicFiltering {
    /// The largest number of samples along the squeezed axis.
    pub fn samples(self) -> u32 {
        match self {
            AnisotropicFiltering::X2 => 2,
            AnisotropicFiltering::X4 => 4,
            AnisotropicFiltering::X8 => 8,
            AnisotropicFiltering::X16 => 16,
        }
    }
}
