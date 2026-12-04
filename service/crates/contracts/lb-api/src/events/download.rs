//! Events of downloads.

use lb_profile_schema::ProfileId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::methods::downloads::info::{DownloadId, DownloadInfo};

/// `download.started`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DownloadStarted {
    /// The profile.
    pub profile: ProfileId,
    /// The download.
    pub download: DownloadInfo,
}
lb_rpc::event!(DownloadStarted, "download.started");

/// `download.progress`, at most once a second per download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DownloadProgress {
    /// The profile.
    pub profile: ProfileId,
    /// The download.
    pub id: DownloadId,
    /// Bytes received.
    pub received_bytes: u64,
    /// Total size, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
}
lb_rpc::event!(DownloadProgress, "download.progress");

/// `download.finished`: completed, cancelled or failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DownloadFinished {
    /// The profile.
    pub profile: ProfileId,
    /// The download in its final state.
    pub download: DownloadInfo,
}
lb_rpc::event!(DownloadFinished, "download.finished");
