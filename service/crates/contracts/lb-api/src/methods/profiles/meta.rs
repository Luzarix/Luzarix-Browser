//! Organisation fields of a profile (everything that is not the model or settings).

use std::collections::BTreeMap;

use lb_profile_schema::profile::{
    FolderName, LabelKey, LabelValue, ProfileColor, ProfileName, Tag,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Name, folder, tags, labels, colour and notes; replaced as a whole by `profiles.update`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileMeta {
    /// Name.
    pub name: ProfileName,
    /// Folder; absent means the root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<FolderName>,
    /// Tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    /// Labels.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<LabelKey, LabelValue>,
    /// Colour mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ProfileColor>,
    /// Notes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
}
