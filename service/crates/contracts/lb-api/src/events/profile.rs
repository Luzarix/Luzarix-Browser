//! Events of profiles.

use std::collections::BTreeMap;

use lb_profile_schema::validation::MessageKey;
use lb_profile_schema::{EngineVersion, ProfileId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::FilePath;
use crate::methods::profiles::info::{ProfileSummary, RunStatus, StartWait};

/// `profile.added`: a profile was created, cloned or imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileAdded {
    /// The profile.
    pub profile: ProfileSummary,
    /// Client whose call caused it; absent when the service itself did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}
lb_rpc::event!(ProfileAdded, "profile.added");

/// `profile.updated`: a profile was changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileUpdated {
    /// The profile after the change.
    pub profile: ProfileSummary,
    /// Client whose call caused it; absent when the service itself did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}
lb_rpc::event!(ProfileUpdated, "profile.updated");

/// `profile.removed`: a profile was deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileRemoved {
    /// Its id.
    pub id: ProfileId,
    /// Client whose call caused it; absent when the service itself did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}
lb_rpc::event!(ProfileRemoved, "profile.removed");

/// `profile.state`: the run status of a profile changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileStateChanged {
    /// The profile.
    pub id: ProfileId,
    /// New status.
    pub status: RunStatus,
    /// What a `starting` profile waits for; told again without it when the start goes on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_for: Option<StartWait>,
    /// Engine version of the run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<EngineVersion>,
    /// Why a start failed or the engine stopped (`crashed`), or why nothing was started (`stopped`: the proxy of the
    /// profile does not answer, or no engine came).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Client whose call caused it; absent when the service itself did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}
lb_rpc::event!(ProfileStateChanged, "profile.state");

/// `profile.warning`: something the user should know about a profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileWarning {
    /// The profile.
    pub id: ProfileId,
    /// What raised it.
    pub source: WarningSource,
    /// Key of the message in the message catalogues.
    pub message_key: MessageKey,
    /// Values for the message's placeholders.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, String>,
}
lb_rpc::event!(ProfileWarning, "profile.warning");

/// What raised a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WarningSource {
    /// The validator.
    Validator,
    /// Network protection (a refused connection, a changed exit country).
    Network,
    /// The engine.
    Engine,
}

/// `profile.export_progress`: progress of `profiles.export`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileExportProgress {
    /// The file being written.
    pub path: FilePath,
    /// Bytes done.
    pub done_bytes: u64,
    /// Bytes in all, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
}
lb_rpc::event!(ProfileExportProgress, "profile.export_progress");

/// `profile.import_progress`: progress of `profiles.import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileImportProgress {
    /// The file being read.
    pub path: FilePath,
    /// Bytes done.
    pub done_bytes: u64,
    /// Bytes in all, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
}
lb_rpc::event!(ProfileImportProgress, "profile.import_progress");
