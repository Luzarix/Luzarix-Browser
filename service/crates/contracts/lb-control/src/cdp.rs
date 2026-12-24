//! The DevTools protocol of a running profile (`automation.cdp.*` of `lba/1`). The engine listens on no port: the
//! service keeps the clients' WebSockets and passes their messages over this channel, unread.

use lb_profile_schema::ProfileId;
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Connects a DevTools client to the browser of a profile; its messages come as `cdp.message`.
    CdpOpen, "cdp.open", CdpConnectionParams => Empty
);
lb_rpc::method!(
    /// Hands a client's message, or a part of it, to the browser.
    CdpSend, "cdp.send", CdpSendParams => Empty
);
lb_rpc::method!(
    /// Disconnects a client: what it changed in the browser (emulation, interception) ends with it.
    CdpClose, "cdp.close", CdpConnectionParams => Empty
);

/// Longest `message` of one `cdp.send` in bytes; a longer one goes in parts.
pub const MAX_PART: usize = 512 * 1024;

/// Id of a connection, given by the service.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct CdpConnection(#[schemars(length(min = 1))] pub String);

/// Params of `cdp.open` and `cdp.close`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CdpConnectionParams {
    /// The profile.
    pub profile: ProfileId,
    /// The connection.
    pub connection: CdpConnection,
}

/// Params of `cdp.send`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CdpSendParams {
    /// The profile.
    pub profile: ProfileId,
    /// The connection.
    pub connection: CdpConnection,
    /// The message (JSON text of the DevTools protocol), or a part of it.
    pub message: String,
    /// Another part of the same message follows.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub more: bool,
}

/// `cdp.message`: a message of the browser to a client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CdpMessage {
    /// The connection.
    pub connection: CdpConnection,
    /// The message (JSON text of the DevTools protocol).
    pub message: String,
}
lb_rpc::event!(CdpMessage, "cdp.message");

/// `cdp.closed`: the browser ended a connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CdpClosed {
    /// The connection.
    pub connection: CdpConnection,
}
lb_rpc::event!(CdpClosed, "cdp.closed");
