//! A download.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::FilePath;
use crate::common::selectors::PageId;

/// A download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DownloadInfo {
    /// Id.
    pub id: DownloadId,
    /// Source URL.
    pub url: String,
    /// Target file.
    pub path: FilePath,
    /// State.
    pub state: DownloadState,
    /// Bytes received.
    pub received_bytes: u64,
    /// Total size, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    /// Page that started it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
}

/// Id of a download.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct DownloadId(#[schemars(regex(pattern = r"^[A-Za-z0-9_-]{1,64}$"))] pub String);

/// State of a download.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum DownloadState {
    InProgress,
    Completed,
    Cancelled,
    Failed,
}
