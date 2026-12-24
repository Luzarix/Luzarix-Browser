//! Events of the network log (`network.log.subscribe`).

use lb_profile_schema::{ProfileId, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::PageId;

/// What kind of worker a script runs as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkerKind {
    /// The worker of one page.
    Dedicated,
    /// The worker the pages of a site share.
    Shared,
    /// The worker between the pages of a site and the network.
    Service,
}

/// The worker that made a request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RequestWorker {
    /// Its kind.
    pub kind: WorkerKind,
    /// The address of its script; only `data:` for a worker whose address is the script itself.
    pub url: String,
}

/// `network.request`: a finished request of a profile. Never bodies, never cookie values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NetworkRequest {
    /// The profile.
    pub profile: ProfileId,
    /// The page, when the request belongs to one: its own, or its dedicated worker's. Shared and service workers
    /// belong to no page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The worker, when one made the request; the loading of its own script counts too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker: Option<RequestWorker>,
    /// URL.
    pub url: String,
    /// Method.
    pub method: String,
    /// HTTP status; absent when the request failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Resource type (`document`, `script`, `xhr`, …).
    pub resource_type: String,
    /// Start.
    pub started_at: Timestamp,
    /// Duration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u32>,
    /// Served from the cache.
    #[serde(default)]
    pub from_cache: bool,
    /// Network error of a failed request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
lb_rpc::event!(NetworkRequest, "network.request");
