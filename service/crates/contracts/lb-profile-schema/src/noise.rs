//! The profile's seed (`noise`): its salt and the root of every choice drawn for it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::seed::Seed;

/// The profile's seed. The engine adds no noise after rendering (ADR 0010): the seed is the profile's salt and draws
/// its own choices (where its renderers run, the on-device model's download, the position near the exit's city, the
/// rhythm of human-like input), the same on every computer. Older files may still carry the retired noise switches;
/// they are read and ignored, and never written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, from = "NoiseFile")]
pub struct Noise {
    /// The profile's salt and the root of its seeded choices.
    pub seed: Seed,
}

/// `noise` as files carry it: the seed and the switches of the post-render noise retired by ADR 0010.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NoiseFile {
    /// The profile's salt and the root of its seeded choices.
    seed: Seed,
    /// Retired (ADR 0010): canvas read-back noise. Read and ignored, never written.
    #[serde(default, rename = "canvas")]
    #[schemars(extend("deprecated" = true))]
    _canvas: bool,
    /// Retired (ADR 0010): WebGL `readPixels` noise. Read and ignored, never written.
    #[serde(default, rename = "webgl")]
    #[schemars(extend("deprecated" = true))]
    _webgl: bool,
    /// Retired (ADR 0010): audio noise. Read and ignored, never written.
    #[serde(default, rename = "audio")]
    #[schemars(extend("deprecated" = true))]
    _audio: bool,
    /// Retired (ADR 0010): client-rect noise. Read and ignored, never written.
    #[serde(default, rename = "client_rects")]
    #[schemars(extend("deprecated" = true))]
    _client_rects: bool,
}

impl From<NoiseFile> for Noise {
    fn from(file: NoiseFile) -> Self {
        Self { seed: file.seed }
    }
}
