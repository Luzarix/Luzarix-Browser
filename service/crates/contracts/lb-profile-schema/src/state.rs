//! The state file `state.json`: what the service learned and pinned for a profile.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::engine_version::EngineVersion;
use crate::profile::ProfileId;
use crate::resolved::Resolved;
use crate::timestamp::Timestamp;

/// State of a profile (`state.json`). Written by the service only; travels with the profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileState {
    /// Format tag, always `"lbp-state/1"`.
    pub schema: StateFormat,
    /// The profile this state belongs to.
    pub profile_id: ProfileId,
    /// Grows by one on every write of this file.
    #[serde(default)]
    pub revision: u64,
    /// Pinned values of the `"auto"` settings.
    #[serde(default)]
    pub resolved: Resolved,
    /// The highest engine version that ever ran the profile; an older engine never runs it (sites would see the
    /// browser get younger).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highest_engine: Option<EngineVersion>,
    /// Usage counters.
    #[serde(default)]
    pub counters: Counters,
    /// Set when the profile was handed over to another user: it does not start until it is reclaimed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transferred: Option<Transferred>,
}

/// Format tag of `state.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum StateFormat {
    /// `lbp-state/1`.
    #[default]
    #[serde(rename = "lbp-state/1")]
    LbpState1,
}

/// Usage counters of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Counters {
    /// Completed starts.
    #[serde(default)]
    pub starts: u64,
    /// Total running time in seconds.
    #[serde(default)]
    pub run_seconds: u64,
    /// Last start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_started_at: Option<Timestamp>,
    /// Last stop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_stopped_at: Option<Timestamp>,
}

/// A hand-over of the profile to another user ("move" mode of a transfer).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Transferred {
    /// When the transfer file was written.
    pub at: Timestamp,
    /// Who received it: the contact name or the recipient code, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 256))]
    pub to: Option<String>,
}
