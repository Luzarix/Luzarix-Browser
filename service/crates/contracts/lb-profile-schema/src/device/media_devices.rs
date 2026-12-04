//! Media devices.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How many devices of each kind `enumerateDevices()` lists; ids are salted per profile and site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaDevices {
    /// Video inputs.
    #[serde(default = "one")]
    #[schemars(range(max = 8))]
    pub cameras: u8,
    /// Audio inputs.
    #[serde(default = "one")]
    #[schemars(range(max = 8))]
    pub microphones: u8,
    /// Audio outputs.
    #[serde(default = "one")]
    #[schemars(range(max = 8))]
    pub speakers: u8,
}

impl Default for MediaDevices {
    fn default() -> Self {
        Self {
            cameras: 1,
            microphones: 1,
            speakers: 1,
        }
    }
}

fn one() -> u8 {
    1
}
