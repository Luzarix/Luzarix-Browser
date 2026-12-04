//! `profiles.clone`.

use lb_profile_schema::profile::ProfileName;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::ProfileInfo;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Copies a stopped profile under a new id; the calling client becomes its creator.
    ProfilesClone, "profiles.clone", ProfileCloneParams => ProfileInfo
);

/// Params of `profiles.clone`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileCloneParams {
    /// Source profile.
    pub profile: ProfileSelector,
    /// Name of the copy.
    pub name: ProfileName,
    /// Copy the site data too (cookies, storage); by default only the settings and the model.
    #[serde(default)]
    pub copy_data: bool,
    /// Give the copy a freshly generated model and seed of the same OS instead of the source's.
    #[serde(default)]
    pub fresh_fingerprint: bool,
}
