//! Browser contexts, one per profile (service → engine).

use lb_profile_schema::ProfileId;
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::digest::ContinuityDigest;
use crate::model::EngineModel;
use crate::route::{ContextPaths, ContextSettings, DataKey, NetworkRoute};

lb_rpc::method!(
    /// Opens a profile in the host: its context gets the model, the route, the data key, the folders and the start
    /// settings; restored tabs and start pages open.
    ContextsOpen, "contexts.open", ContextOpenParams => Empty
);
lb_rpc::method!(
    /// Closes a profile's context; with `flush`, cookies, storage and the session are written first.
    ContextsClose, "contexts.close", ContextCloseParams => Empty
);
lb_rpc::method!(
    /// Writes cookies, storage and the session of a context to disk now.
    ContextsFlush, "contexts.flush", ContextTarget => Empty
);
lb_rpc::method!(
    /// Writes the context's LevelDB databases (Local Storage, service worker registrations, the index of file systems)
    /// anew without overwritten and deleted records; everything current stays. The service asks for it at every
    /// orderly stop. SQLite files are compacted by the service, on the copies of an export.
    ContextsCompact, "contexts.compact", ContextTarget => CompactResult
);
lb_rpc::method!(
    /// Takes the continuity digest of a context.
    ContextsDigest, "contexts.digest", ContextTarget => ContinuityDigest
);

/// Params of `contexts.open`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContextOpenParams {
    /// The profile; every later call names it by this id.
    pub profile: ProfileId,
    /// The resolved device model.
    pub model: Box<EngineModel>,
    /// Network route through the gateway.
    pub network: NetworkRoute,
    /// The profile's data key.
    pub data_key: DataKey,
    /// Folders.
    pub paths: ContextPaths,
    /// Start settings.
    pub settings: ContextSettings,
}

/// Params of `contexts.close`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContextCloseParams {
    /// The profile.
    pub profile: ProfileId,
    /// Write data and the session first.
    #[serde(default = "on")]
    pub flush: bool,
}

fn on() -> bool {
    true
}

/// Params that name a context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContextTarget {
    /// The profile.
    pub profile: ProfileId,
}

/// Result of `contexts.compact`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompactResult {
    /// Size of these databases before, in bytes.
    pub before_bytes: u64,
    /// Size after.
    pub after_bytes: u64,
}
