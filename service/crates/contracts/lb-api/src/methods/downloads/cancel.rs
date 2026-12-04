//! `downloads.cancel`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::DownloadId;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Cancels a download in progress.
    DownloadsCancel, "downloads.cancel", CancelParams => Empty
);

/// Params of `downloads.cancel`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CancelParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The download.
    pub download: DownloadId,
}
