//! `profiles.check_leaks`.

use lb_profile_schema::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// Looks for ways past the route of a running profile: the engine's own connections, the addresses WebRTC shows
    /// and the names this computer was asked for. Takes about ten seconds; a blank background tab does the page's part.
    ProfilesCheckLeaks, "profiles.check_leaks", ProfileTarget => LeakReport
);

/// Result of `profiles.check_leaks`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeakReport {
    /// When it was checked.
    pub checked_at: Timestamp,
    /// The addresses sites see now (empty when no IP service answered).
    pub exit_ips: Vec<String>,
    /// One finding per check, always all of them.
    pub findings: Vec<LeakFinding>,
}

/// What one check found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeakFinding {
    /// The check.
    pub check: LeakCheck,
    /// Its verdict.
    pub verdict: LeakVerdict,
    /// The addresses or names the verdict rests on: the leaked ones for `leak`, the differing ones for `differs`, for
    /// `ok` what WebRTC shows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    /// Why there is no verdict (`unknown`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// A check for leaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LeakCheck {
    /// Every connection of the engine's processes goes to the profile's gateway, every UDP socket stays on loopback.
    Connections,
    /// The addresses in WebRTC's candidates.
    Webrtc,
    /// This computer's resolver is not asked for the names of the profile's sites.
    Dns,
}

/// Verdict of a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LeakVerdict {
    /// Nothing gets past the route.
    Ok,
    /// WebRTC shows another address than sites see, but not one of this computer.
    Differs,
    /// Something of this computer shows, or goes past the route.
    Leak,
    /// The check could not be made.
    Unknown,
}
