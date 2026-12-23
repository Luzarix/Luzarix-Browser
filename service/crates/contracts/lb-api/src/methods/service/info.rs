//! `service.info`.

use lb_profile_schema::EngineVersion;
use lb_profile_schema::Timestamp;
use lb_profile_schema::device::os::{CpuArch, OsName};
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::session::ClientName;

lb_rpc::method!(
    /// Version, host, data folder and counts of the service.
    ServiceInfo, "service.info", Empty => ServiceStatus
);

/// Result of `service.info`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ServiceStatus {
    /// Version of `lbd`.
    pub version: String,
    /// API versions it speaks.
    pub api_versions: Vec<String>,
    /// OS of the computer.
    pub os: OsName,
    /// Architecture of the computer.
    pub arch: CpuArch,
    /// The service's data folder.
    pub data_dir: String,
    /// Number of profiles.
    pub profiles: u64,
    /// Number of running profiles.
    pub running: u64,
    /// Installed engine versions, newest first.
    pub engines: Vec<EngineVersion>,
    /// Connected clients.
    pub clients: Vec<ConnectedClient>,
    /// Remote access over WebSocket is on.
    pub remote_access: bool,
    /// Version of the Widevine module the engines get; absent while the setting is off or before the first download.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widevine: Option<String>,
    /// Chrome's on-device translation as the engines get it; absent while the setting is off or before the first download.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation_models: Option<TranslationModels>,
}

/// Chrome's on-device translation (`Translator`) as the engines get it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TranslationModels {
    /// Version of Google's TranslateKit library.
    pub library: String,
    /// Installed language packs by Chrome's name of the pair (`en_es`).
    pub language_packs: Vec<String>,
}

/// A connected client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConnectedClient {
    /// Its name from `session.hello`.
    pub name: ClientName,
    /// When it connected.
    pub since: Timestamp,
}
