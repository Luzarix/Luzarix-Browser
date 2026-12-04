//! `input.schedule`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::input::InputEvent;
use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Hands the engine a timed list of events; the engine plays it itself, without the delays of the channel.
    InputSchedule, "input.schedule", ScheduleParams => ScheduleResult
);

/// Params of `input.schedule`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScheduleParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The events, ordered by time.
    #[schemars(length(min = 1, max = 10000))]
    pub events: Vec<ScheduledEvent>,
}

/// An event and its time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScheduledEvent {
    /// Milliseconds from the start of the schedule.
    pub at_ms: u32,
    /// The event.
    pub event: InputEvent,
}

/// Result of `input.schedule`, returned when the schedule has been played.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScheduleResult {
    /// Events played.
    pub played: u32,
    /// Real duration.
    pub duration_ms: u32,
}
