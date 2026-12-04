//! Events of the network log (`network.log.subscribe`).

use lb_profile_schema::{ProfileId, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::PageId;

/// `network.request`: a finished request of a profile. Never bodies, never cookie values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NetworkRequest {
    /// The profile.
    pub profile: ProfileId,
    /// The page, when the request belongs to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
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
