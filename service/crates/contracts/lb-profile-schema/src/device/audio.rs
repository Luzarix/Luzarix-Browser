//! Audio output.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The default audio output; latencies follow from the OS and the sample rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Audio {
    /// Sample rate in Hz (`AudioContext.sampleRate`).
    #[serde(default = "default_sample_rate")]
    #[schemars(extend("enum" = [44100, 48000, 88200, 96000, 192000]))]
    pub sample_rate: u32,
    /// Channels of the output (`destination.maxChannelCount`).
    #[serde(default = "default_channels")]
    #[schemars(range(min = 1, max = 32))]
    pub max_channel_count: u8,
}

impl Default for Audio {
    fn default() -> Self {
        Self {
            sample_rate: default_sample_rate(),
            max_channel_count: default_channels(),
        }
    }
}

fn default_sample_rate() -> u32 {
    48000
}

fn default_channels() -> u8 {
    2
}
