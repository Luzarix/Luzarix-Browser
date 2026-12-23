//! `service.remote_access.*`: access to the API over the network as it is now, and its token. It is turned on and
//! set up in the settings ([`super::settings::RemoteAccess`]).

use std::net::IpAddr;

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::session::ApiToken;

lb_rpc::method!(
    /// Whether the service listens to the network now: where, with which certificate, for how many clients.
    ServiceRemoteAccessStatus, "service.remote_access.status", Empty => RemoteAccessStatus
);

lb_rpc::method!(
    /// The token network clients pass in `session.hello`; made when there is none yet. Only for clients on this
    /// computer.
    ServiceRemoteAccessToken, "service.remote_access.token", Empty => RemoteAccessToken
);

lb_rpc::method!(
    /// Makes another token; clients connected with the old one are disconnected. Only for clients on this computer.
    ServiceRemoteAccessReplaceToken, "service.remote_access.replace_token", Empty => RemoteAccessToken
);

/// Result of `service.remote_access.status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoteAccessStatus {
    /// The setting is on.
    pub enabled: bool,
    /// Where the service listens; absent while it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listening: Option<RemoteEndpoint>,
    /// Why it does not listen although the setting is on (a port in use, for example).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Connected network clients.
    pub clients: u32,
}

/// Where the service listens to the network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoteEndpoint {
    /// The address (`127.0.0.1`; `0.0.0.0`: every IPv4 address of the computer).
    pub address: IpAddr,
    /// The port.
    pub port: u16,
    /// SHA-256 of the certificate (`AB:CD:…`), for clients to pin; absent on a loopback address, which has no TLS:
    /// there the URL is `ws://`, with a fingerprint it is `wss://`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
}

/// Result of `service.remote_access.token` and `service.remote_access.replace_token`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoteAccessToken {
    /// The token.
    pub token: ApiToken,
}
