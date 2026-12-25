//! Proxy and UDP behaviour of a profile. Every connection of the engine goes through the service's gateway, with or
//! without a proxy; an unreachable proxy is an error, never a direct connection.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Network settings of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Network {
    /// The proxy (an entry of the service's proxy list); absent means a direct connection through the gateway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<ProxyId>,
    /// What WebRTC shows to sites.
    #[serde(default)]
    pub webrtc: WebRtcMode,
    /// QUIC (HTTP/3).
    #[serde(default)]
    pub quic: QuicMode,
    /// Optional blocking of heavy content to save traffic (pages may behave differently).
    #[serde(default)]
    pub blocking: ContentBlocking,
}

/// Identifier of a proxy in the service's proxy list (UUID).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct ProxyId(pub Uuid);

/// WebRTC behaviour. Local candidates are always masked by `.local` mDNS names, as in Chrome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WebRtcMode {
    /// As Chrome on the route: real UDP through the proxy, and a network that blocks UDP when the proxy carries none.
    #[default]
    Auto,
    /// Real UDP through the proxy; candidates carry the proxy's exit IP.
    ProxyUdp,
    /// Like Chrome under the policy `disable_non_proxied_udp`.
    TcpOnly,
    /// No candidates, like Chrome under an enterprise policy.
    Disabled,
    /// Plain WebRTC; only valid without a proxy.
    Direct,
}

/// QUIC (HTTP/3) behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QuicMode {
    /// On when the proxy carries UDP, off otherwise (what Chrome does when UDP is unavailable).
    #[default]
    Auto,
    /// Always off.
    Disabled,
}

/// Content the engine does not load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContentBlocking {
    /// Images.
    #[serde(default)]
    pub images: bool,
    /// Audio and video.
    #[serde(default)]
    pub media: bool,
    /// Web fonts.
    #[serde(default)]
    pub fonts: bool,
}
