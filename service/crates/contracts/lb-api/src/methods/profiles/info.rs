//! What the service reports about a profile.

use std::collections::BTreeMap;

use lb_profile_schema::device::os::OsName;
use lb_profile_schema::locale::CountryCode;
use lb_profile_schema::network::ProxyId;
use lb_profile_schema::profile::{FolderName, ProfileColor, ProfileName, Tag};
use lb_profile_schema::validation::MessageKey;
use lb_profile_schema::{EngineVersion, Profile, ProfileId, ProfileState, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A profile with its state and run status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileInfo {
    /// `profile.json`.
    pub profile: Profile,
    /// `state.json`.
    pub state: ProfileState,
    /// Run status.
    pub status: RunStatus,
    /// What a `starting` profile waits for before its engine host can start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_for: Option<StartWait>,
    /// Client that created the profile.
    pub creator: String,
    /// Engine version running it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<EngineVersion>,
    /// Client that started the running instance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_by: Option<String>,
    /// Why the last start failed or the profile stopped on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// WebSocket URL of the CDP endpoint while it is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cdp_url: Option<String>,
    /// How an imported profile compared with the sender's at its first start here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuity: Option<ContinuityReport>,
}

/// The first-start comparison of an imported profile (`docs/reference/transfer.md`, "Continuity differences").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContinuityReport {
    /// What differs; empty: moved completely.
    pub differences: Vec<ContinuityDifference>,
}

/// One difference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContinuityDifference {
    /// Key of the message in the message catalogues (`transfer.difference.proxy`).
    pub message_key: MessageKey,
    /// Values for the message's placeholders.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, String>,
}

/// One row of a profile list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileSummary {
    /// Id.
    pub id: ProfileId,
    /// Name.
    pub name: ProfileName,
    /// Folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<FolderName>,
    /// Tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    /// Labels.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<String, String>,
    /// Colour mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ProfileColor>,
    /// OS of the device model.
    pub os: OsName,
    /// Proxy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<ProxyId>,
    /// The way through the Tor network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tor: Option<TorUse>,
    /// Run status.
    pub status: RunStatus,
    /// What a `starting` profile waits for before its engine host can start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_for: Option<StartWait>,
    /// Revision of `profile.json`.
    pub revision: u64,
    /// Handed over to another user; does not start until reclaimed.
    #[serde(default)]
    pub transferred: bool,
    /// Last start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_started_at: Option<Timestamp>,
}

/// A profile's way through the Tor network.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TorUse {
    /// The country it was told to leave in; absent: any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<CountryCode>,
    /// The country it leaves in, or left in when it ran last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<CountryCode>,
}

/// Run status of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    /// Not running.
    #[default]
    Stopped,
    /// Engine starting.
    Starting,
    /// Running.
    Running,
    /// Stopping cleanly.
    Stopping,
    /// The engine stopped unexpectedly.
    Crashed,
}

/// What holds a start up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StartWait {
    /// The engine is still being downloaded or unpacked (`engines.install_state`); the start goes on by itself.
    Engine,
    /// The program is still connecting to the Tor network (`tor.status`); the start goes on by itself.
    Tor,
}
