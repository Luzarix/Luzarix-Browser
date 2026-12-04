//! `downloads.set_dir`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::FilePath;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Folder where the profile saves downloads without asking.
    DownloadsSetDir, "downloads.set_dir", SetDirParams => Empty
);

/// Params of `downloads.set_dir`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetDirParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The folder.
    pub path: FilePath,
}
