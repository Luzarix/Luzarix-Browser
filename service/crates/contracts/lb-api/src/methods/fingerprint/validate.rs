//! `fingerprint.validate`.

use lb_profile_schema::diagnostics::Diagnostics;
use lb_profile_schema::locale::{CountryCode, Locale};
use lb_profile_schema::network::Network;
use lb_profile_schema::{Device, ProfileId, ValidationReport};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Checks the consistency of a device model (with its locale and network when given).
    FingerprintValidate, "fingerprint.validate", ValidateParams => ValidationReport
);

/// Params of `fingerprint.validate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidateParams {
    /// The model.
    pub device: Device,
    /// Locale settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    /// Network settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<Network>,
    /// Diagnostic switches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Diagnostics>,
    /// Exit country of the proxy, for the locale rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_country: Option<CountryCode>,
    /// The profile the model belongs to: the others are held against it (`device.one_of_a_kind`). Absent: a profile
    /// still to be made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileId>,
}
