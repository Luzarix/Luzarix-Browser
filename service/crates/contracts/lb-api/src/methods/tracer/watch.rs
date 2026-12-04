//! `tracer.watch`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Sends `tracer.changed` events while the model of a page changes, at most once per `min_interval_ms`.
    TracerWatch, "tracer.watch", WatchParams => WatchResult
);

/// Params of `tracer.watch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WatchParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// Smallest interval between two events (250 ms by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 50, max = 60000))]
    pub min_interval_ms: Option<u32>,
}

/// Result of `tracer.watch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WatchResult {
    /// Id of the watch, for `tracer.unwatch` and in the events.
    pub watch: WatchId,
}

/// Id of a watch.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct WatchId(#[schemars(regex(pattern = r"^[A-Za-z0-9_-]{1,64}$"))] pub String);
