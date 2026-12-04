//! `frames.close`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::open::FramesId;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Ends a frame delivery.
    FramesClose, "frames.close", FramesCloseParams => Empty
);

/// Params of `frames.close`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FramesCloseParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The delivery.
    pub frames: FramesId,
}
