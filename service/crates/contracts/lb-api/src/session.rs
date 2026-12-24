//! `session.hello`: the first request of every connection.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Opens the session: versions, the client's name and the events it wants.
    SessionHello, "session.hello", HelloParams => HelloResult
);

/// Params of `session.hello`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HelloParams {
    /// `name/version` of the client (`luzarix-browser-manager/0.3.0`); recorded as the creator of the profiles it
    /// creates and as `by` in the events its calls cause.
    pub client: ClientName,
    /// API versions the client speaks; the service picks the highest common one or fails with `incompatible`.
    #[schemars(length(min = 1))]
    pub versions: Vec<ApiVersion>,
    /// Events this connection receives: exact names (`profile.state`) or a group with `*` (`page.*`).
    #[serde(default)]
    pub events: Vec<EventFilter>,
    /// Token of remote access; required on a WebSocket connection, ignored on the local pipe or socket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<ApiToken>,
}

/// The token of remote access, as `service.remote_access.token` gives it. Keep it like a password.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ApiToken(#[schemars(length(min = 1, max = 256))] pub String);

// Written by hand, so that no log shows the token.
impl std::fmt::Debug for ApiToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiToken(..)")
    }
}

/// Result of `session.hello`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HelloResult {
    /// The version chosen for this connection.
    pub version: ApiVersion,
    /// `lbd/<version>`.
    pub service: String,
    /// The client's name as recorded.
    pub client: ClientName,
    /// Methods this service implements for this client: a network client is not offered those that only a program on
    /// the service's computer can call.
    pub methods: Vec<String>,
    /// Events this service can send.
    pub events: Vec<String>,
}

/// `name/version` of a client: a name of letters, digits, `.`, `_`, `-`, a slash and a version.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ClientName(
    #[schemars(regex(pattern = r"^[A-Za-z0-9._-]{1,64}/[A-Za-z0-9.+_-]{1,32}$"))] pub String,
);

/// An API version `major.minor` (`1.0`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ApiVersion(#[schemars(regex(pattern = r"^[1-9][0-9]*\.(0|[1-9][0-9]*)$"))] pub String);

/// An event name or a group pattern (`page.*`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct EventFilter(#[schemars(regex(pattern = r"^[a-z_]+\.([a-z_]+|\*)$"))] pub String);
