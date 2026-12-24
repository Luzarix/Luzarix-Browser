//! The host's lifecycle: `host.hello` (engine → service), `host.stats`, `host.log_level`, `host.shutdown`
//! (service → engine), the events `host.ready`, `host.child_crashed`, `host.warning` and `host.windows_closed`
//! (engine → service).

use std::collections::BTreeMap;

use lb_api::common::selectors::PageId;
use lb_api::session::ApiVersion;
use lb_profile_schema::{EngineVersion, ProfileId};
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// First message of the engine on its channel: proves it is the host the service started.
    HostHello, "host.hello", HostHelloParams => HostHelloResult
);
lb_rpc::method!(
    /// Memory and CPU of every process of the host.
    HostStats, "host.stats", Empty => HostStatsResult
);
lb_rpc::method!(
    /// Turns the engine's log categories up or down while it runs.
    HostLogLevel, "host.log_level", LogLevelParams => Empty
);
lb_rpc::method!(
    /// Closes every context (flushing their data) and exits; the service kills the job after `timeout_ms`.
    HostShutdown, "host.shutdown", ShutdownParams => Empty
);

/// Params of `host.hello`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostHelloParams {
    /// The one-time token from the environment.
    pub token: String,
    /// Version of the engine build.
    pub engine_version: EngineVersion,
    /// `lbc` versions the engine speaks.
    #[schemars(length(min = 1))]
    pub versions: Vec<ApiVersion>,
    /// What this build can do.
    pub capabilities: Vec<Capability>,
    /// Process id of the browser process.
    pub pid: u32,
}

/// Result of `host.hello`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostHelloResult {
    /// The version chosen for the channel.
    pub version: ApiVersion,
    /// Initial log level per category.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub log_levels: BTreeMap<String, LogLevel>,
}

/// Something an engine build can do; the service enables features by capability, never by version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Several profiles in one host (the pooled mode).
    PooledContexts,
    /// The offscreen window host.
    OffscreenWindow,
    /// Frames into a shared-memory ring.
    RingFrames,
    /// Frames as a shared GPU texture.
    GpuTexture,
    /// Hardware video encoding of the window.
    VideoEncode,
    /// The page model.
    Tracer,
    /// Timed input schedules played by the engine.
    InputSchedule,
    /// Profile data encrypted with the profile's own key.
    ProfileDataKey,
    /// Device-bound session keys kept in software, inside the profile.
    SoftwareSessionKeys,
    /// Secure preferences signed with the profile's key instead of the computer's.
    PortablePreferences,
    /// The hardened CDP endpoint.
    Cdp,
    /// Extensions installed, switched and removed through the engine (`extensions.*`).
    Extensions,
}

/// Verbosity of a log category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum LogLevel {
    Off,
    Error,
    Warning,
    Info,
    Debug,
    Trace,
}

/// Params of `host.log_level`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LogLevelParams {
    /// Category (`fingerprint.webgl`, `network`, `capture`, …) or `*` for all.
    pub category: String,
    /// New level.
    pub level: LogLevel,
}

/// Params of `host.shutdown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShutdownParams {
    /// Time the service waits before it ends the job.
    #[schemars(range(min = 1000, max = 600_000))]
    pub timeout_ms: u32,
}

/// Result of `host.stats`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostStatsResult {
    /// Every process of the host.
    pub processes: Vec<ProcessStats>,
}

/// One process of a host.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessStats {
    /// Process id.
    pub pid: u32,
    /// Kind.
    pub kind: ProcessKind,
    /// Private memory in bytes.
    pub memory_bytes: u64,
    /// CPU use over the last second, 100 = one core.
    pub cpu_percent: f64,
    /// Profile a renderer belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileId>,
}

/// Kind of process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum ProcessKind {
    Browser,
    Gpu,
    Network,
    Renderer,
    Utility,
    Other,
}

/// `host.ready`: the browser process is up and accepts `contexts.open`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostReady {}
lb_rpc::event!(HostReady, "host.ready");

/// `host.child_crashed`: a child process ended unexpectedly (a renderer crash is a crashed tab).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostChildCrashed {
    /// Process id.
    pub pid: u32,
    /// Kind.
    pub kind: ProcessKind,
    /// Exit code.
    pub exit_code: i64,
    /// Profile of a crashed renderer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileId>,
    /// Pages that crashed with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<PageId>,
    /// Local crash dump, when one was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dump: Option<String>,
}
lb_rpc::event!(HostChildCrashed, "host.child_crashed");

/// `host.warning`: something the service should log or show (a refused socket, an unavailable feature).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostWarning {
    /// Log category.
    pub category: String,
    /// English text; never secrets or cookie values.
    pub message: String,
    /// Profile it concerns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileId>,
}
lb_rpc::event!(HostWarning, "host.warning");

/// `host.windows_closed`: the user closed the last window of a profile in a visible host; the service stops the
/// profile as `profiles.stop` does (the engine keeps the closed window for the next start's session).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostWindowsClosed {
    /// The profile.
    pub profile: ProfileId,
}
lb_rpc::event!(HostWindowsClosed, "host.windows_closed");
