//! `profiles.start`.

use lb_profile_schema::start::WindowMode;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::ProfileInfo;
use crate::common::selectors::ProfileSelector;
use crate::methods::engines::choice::EngineChoice;

lb_rpc::method!(
    /// Starts a profile; returns once `starting`, progress follows as `profile.state`. Without an installed engine the
    /// start has one installed and waits for it (`waiting_for`). Fails with
    /// `validation_failed` on validator errors (unless `confirm_errors`), `invalid_state` for a handed-over profile,
    /// `incompatible` for an engine older than the profile has used.
    ProfilesStart, "profiles.start", ProfileStartParams => ProfileInfo
);

/// Params of `profiles.start`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileStartParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Window mode of this run; the profile's setting by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_mode: Option<WindowMode>,
    /// Engine of this run; the service's default engine by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<EngineChoice>,
    /// Start despite validator errors.
    #[serde(default)]
    pub confirm_errors: bool,
}
