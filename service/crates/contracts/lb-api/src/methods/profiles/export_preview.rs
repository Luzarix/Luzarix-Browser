//! `profiles.export_preview`.

use std::collections::BTreeMap;

use lb_profile_schema::ProfileId;
use lb_profile_schema::profile::ProfileName;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// What an export of these profiles would take, by part and by site; nothing is written.
    ProfilesExportPreview, "profiles.export_preview", ExportPreviewParams => ExportPreview
);

/// Params of `profiles.export_preview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportPreviewParams {
    /// The profiles.
    #[schemars(length(min = 1, max = 1000))]
    pub profiles: Vec<ProfileSelector>,
}

/// Result of `profiles.export_preview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportPreview {
    /// One entry per asked profile, in their order.
    pub profiles: Vec<ExportPreviewProfile>,
}

/// What one profile holds that an export can take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportPreviewProfile {
    /// Id.
    pub id: ProfileId,
    /// Name.
    pub name: ProfileName,
    /// Bytes on disk of every part an export can include, before compaction and compression.
    pub parts: BTreeMap<String, u64>,
    /// Bytes by site, of the data that `exclude_sites` can leave out.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sites: BTreeMap<String, u64>,
}
