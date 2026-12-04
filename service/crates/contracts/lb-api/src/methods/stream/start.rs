//! `stream.start`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::FilePath;
use crate::common::geometry::Size;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Encodes a page's window with the hardware encoder and sends it to a WebSocket (Annex-B / OBU with
    /// timestamps, for WebCodecs) or a file.
    StreamStart, "stream.start", StreamStartParams => StreamHandle
);

/// Params of `stream.start`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StreamStartParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Codec.
    #[serde(default)]
    pub codec: VideoCodec,
    /// Frames per second.
    #[serde(default = "default_fps")]
    #[schemars(range(min = 1, max = 120))]
    pub fps: u16,
    /// Scale the video down to fit this size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_size: Option<Size>,
    /// Where the stream goes.
    #[serde(default)]
    pub to: StreamTarget,
}

fn default_fps() -> u16 {
    30
}

/// Video codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VideoCodec {
    /// H.264.
    #[default]
    H264,
    /// HEVC.
    Hevc,
    /// AV1.
    Av1,
}

/// Where a stream goes.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StreamTarget {
    /// A WebSocket URL of the service, returned in the result.
    #[default]
    Websocket,
    /// A file.
    File(FilePath),
}

/// Result of `stream.start`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StreamHandle {
    /// Id for `stream.stop`.
    pub stream: String,
    /// WebSocket URL with its token (`websocket` target).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}
