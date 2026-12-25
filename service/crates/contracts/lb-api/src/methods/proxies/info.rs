//! A proxy of the list and the result of its check. Passwords are never returned.

use lb_profile_schema::Timestamp;
use lb_profile_schema::exit_system::ExitSystem;
use lb_profile_schema::network::ProxyId;
use lb_profile_schema::resolved::Exit;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A proxy of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyInfo {
    /// Id.
    pub id: ProxyId,
    /// Name given by the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Protocol.
    pub protocol: ProxyProtocol,
    /// Host name or address.
    pub host: String,
    /// Port.
    pub port: u16,
    /// User name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// A password is stored (in the service's secrets).
    pub has_password: bool,
    /// Tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// URL that changes the exit IP (mobile proxies).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate_url: Option<String>,
    /// Profiles that use it.
    pub used_by: u32,
    /// Result of the last check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_check: Option<ProxyCheck>,
}

/// Proxy protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum ProxyProtocol {
    Http,
    Https,
    Socks4,
    Socks4a,
    Socks5,
}

/// A proxy as a URL: `protocol://[user:password@]host:port`, `@`, `:`, `/` and `%` in the name and password as `%XX`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ProxyUrl(
    #[schemars(regex(
        pattern = r"^(http|https|socks4|socks4a|socks5)://([^@/\s]+@)?([^@/\s:\[\]]+|\[[0-9A-Fa-f:.]+\]):[0-9]{1,5}$"
    ))]
    pub String,
);

/// Result of a proxy check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyCheck {
    /// The proxy works.
    pub ok: bool,
    /// When it was checked.
    pub checked_at: Timestamp,
    /// Round trip through the proxy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u32>,
    /// Exit IP, country, city, UDP support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<Exit>,
    /// The system of the device it leaves by, as sites read it from the TCP handshake. A profile of another system
    /// behind it is recognised as one behind a proxy. Absent when the service that tells it did not answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<ExitSystem>,
    /// The last check that still found another exit address: the proxy has the present one since a later moment. Absent
    /// while no change was seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_after: Option<Timestamp>,
    /// The shortest life of an exit address, in seconds, of those the checks saw come and go although nobody asked for
    /// another one: no address lasted longer than this in that case. Sites see the address change during a visit then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_lasts_s: Option<u32>,
    /// The proxy resolves host names itself (no local DNS).
    #[serde(default)]
    pub remote_dns: bool,
    /// The exit has IPv6.
    #[serde(default)]
    pub ipv6: bool,
    /// What went wrong.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<ProxyFailure>,
    /// Why it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// What went wrong with a proxy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProxyFailure {
    /// The proxy does not answer, or drops the connection.
    Unreachable,
    /// It wants a user name and password, or other ones.
    Auth,
    /// It answers and will not connect.
    Refused,
    /// Its answer is not one of this proxy type.
    Protocol,
    /// A host name was not found.
    Resolve,
    /// It connects, and no IP service answers through it.
    NoExit,
}
