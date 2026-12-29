//! `frames.open`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::geometry::Size;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Starts delivering a page's frames: a shared-memory ring (layout of `docs/reference/frames.md`) or a shared GPU texture.
    /// Frames are produced only when the picture changes. The delivery ends with `frames.close` or with the connection
    /// that opened it, so a client that is gone costs nothing.
    FramesOpen, "frames.open", FramesOpenParams => FramesHandle
);

/// Params of `frames.open`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FramesOpenParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Ring or texture.
    pub kind: FramesKind,
    /// Frames per second at most (60 by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 240))]
    pub max_fps: Option<u16>,
    /// Scale the frames down to fit this size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_size: Option<Size>,
}

/// How frames are delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FramesKind {
    /// Shared memory ring, BGRA, readable from any language.
    Ring,
    /// Shared GPU textures (D3D11 on Windows, `lfr` 1.1), zero copy; opened by names that follow from the ring's.
    Texture,
}

/// Result of `frames.open`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FramesHandle {
    /// Id for `frames.close` and `frames.stats`.
    pub frames: FramesId,
    /// Ring or texture.
    pub kind: FramesKind,
    /// Name of the ring's shared memory section; texture frames name their textures and fence after it.
    pub name: String,
    /// Size of the ring in bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    /// Layout tag of the ring (`lfr/1`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// Current frame size in device pixels.
    pub width: u32,
    /// Current frame size in device pixels.
    pub height: u32,
}

/// Id of a frame delivery.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct FramesId(#[schemars(regex(pattern = r"^[A-Za-z0-9_-]{1,64}$"))] pub String);
