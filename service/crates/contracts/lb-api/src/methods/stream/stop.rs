//! `stream.stop`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Ends a stream.
    StreamStop, "stream.stop", StreamStopParams => StreamTotals
);

/// Params of `stream.stop`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StreamStopParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The stream.
    pub stream: String,
}

/// Totals of a stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StreamTotals {
    /// Frames sent.
    pub frames: u64,
    /// Bytes sent.
    pub bytes: u64,
}
