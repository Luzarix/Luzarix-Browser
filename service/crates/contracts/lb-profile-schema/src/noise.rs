//! Deterministic noise of readback surfaces.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::seed::Seed;

/// The seed and the switches of the noise. Noise is deterministic: the same seed, page and input give the same
/// output, in every frame and worker, on every computer. Every switch is off by default (ADR 0010): noise after
/// rendering is detectable (read-back paths disagree, exact scenes and bit-exact audio graphs change).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Noise {
    /// Root of every noise stream and identifier salt of the profile.
    pub seed: Seed,
    /// Canvas 2D and OffscreenCanvas readback (`getImageData`, `toDataURL`, `toBlob`, `convertToBlob`).
    #[serde(default)]
    pub canvas: bool,
    /// WebGL `readPixels`.
    #[serde(default)]
    pub webgl: bool,
    /// `OfflineAudioContext` results and `AnalyserNode` data.
    #[serde(default)]
    pub audio: bool,
    /// Rectangles returned by `getBoundingClientRect` and `getClientRects` (never the layout itself).
    #[serde(default)]
    pub client_rects: bool,
}

