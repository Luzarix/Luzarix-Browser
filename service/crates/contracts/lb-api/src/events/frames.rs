//! Events of frame deliveries.

use lb_profile_schema::ProfileId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::methods::frames::open::FramesId;

/// `frames.stats`: once a second per open delivery.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FramesStats {
    /// The profile.
    pub profile: ProfileId,
    /// The delivery.
    pub frames: FramesId,
    /// Frames delivered in the last second.
    pub fps: f64,
    /// Frames dropped since it opened (the reader was slower).
    pub dropped: u64,
    /// Capture-to-delivery latency in milliseconds.
    pub latency_ms: f64,
}
lb_rpc::event!(FramesStats, "frames.stats");
