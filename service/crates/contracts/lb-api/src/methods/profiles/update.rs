//! `profiles.update`.

use lb_profile_schema::Device;
use lb_profile_schema::automation::Automation;
use lb_profile_schema::behavior::Behavior;
use lb_profile_schema::diagnostics::Diagnostics;
use lb_profile_schema::locale::Locale;
use lb_profile_schema::network::Network;
use lb_profile_schema::noise::Noise;
use lb_profile_schema::start::Start;
use lb_profile_schema::validation::FieldPath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::ProfileInfo;
use super::meta::ProfileMeta;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Changes a profile: every given section replaces the stored one whole; the revision grows by one. A changed
    /// `device` or `noise` needs the profile stopped (`invalid_state`).
    ProfilesUpdate, "profiles.update", ProfileUpdateParams => ProfileInfo
);

/// Params of `profiles.update`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileUpdateParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Act on a profile created by another client.
    #[serde(default)]
    pub force: bool,
    /// Fail with `conflict` unless the stored revision equals this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_revision: Option<u64>,
    /// Name, folder, tags, labels, colour, notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<ProfileMeta>,
    /// Device model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<Box<Device>>,
    /// Locale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    /// Network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<Network>,
    /// The profile's seed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise: Option<Noise>,
    /// Behaviour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behavior: Option<Behavior>,
    /// Start settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Start>,
    /// Automation settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub automation: Option<Automation>,
    /// Diagnostic switches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Diagnostics>,
    /// Fields the user fixed by hand (ADR 0009), replacing the stored list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 64))]
    pub locks: Option<Vec<FieldPath>>,
}
