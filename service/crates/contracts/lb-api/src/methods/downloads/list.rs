//! `downloads.list`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::DownloadInfo;
use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// Downloads of the running profile.
    DownloadsList, "downloads.list", ProfileTarget => DownloadList
);

/// Result of `downloads.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DownloadList {
    /// The downloads, newest first.
    pub downloads: Vec<DownloadInfo>,
}
