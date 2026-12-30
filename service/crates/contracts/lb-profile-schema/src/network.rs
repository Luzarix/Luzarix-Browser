//! Route and UDP behaviour of a profile. Every connection of the engine goes through the service's gateway, whatever the
//! route is; a proxy that does not answer, or Tor that is not connected, is an error, never a direct connection.

mod written;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::locale::CountryCode;

/// Network settings of a profile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "written::Written", into = "written::Written")]
pub struct Network {
    /// The way to the internet: written as `proxy` or `tor`; direct when neither is there.
    pub route: Route,
    /// What WebRTC shows to sites.
    pub webrtc: WebRtcMode,
    /// QUIC (HTTP/3).
    pub quic: QuicMode,
    /// Optional blocking of heavy content to save traffic (pages may behave differently).
    pub blocking: ContentBlocking,
}

/// How the connections of a profile reach the internet.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Route {
    /// From this computer's own address.
    #[default]
    Direct,
    /// Through an entry of the service's proxy list.
    Proxy(ProxyId),
    /// Through the Tor network.
    Tor(TorRoute),
}

impl Route {
    /// The proxy of a route through one. `None` does not mean a direct route: ask [`Route::is_direct`] for that.
    pub fn proxy(&self) -> Option<&ProxyId> {
        match self {
            Self::Proxy(proxy) => Some(proxy),
            Self::Direct | Self::Tor(_) => None,
        }
    }

    /// Tor's settings of a route through it.
    pub fn tor(&self) -> Option<&TorRoute> {
        match self {
            Self::Tor(tor) => Some(tor),
            Self::Direct | Self::Proxy(_) => None,
        }
    }

    /// Whether connections leave from this computer's own address.
    pub fn is_direct(&self) -> bool {
        matches!(self, Self::Direct)
    }

    /// Whether sites see the connections of both routes come from one address. In Tor every profile has circuits of its
    /// own.
    pub fn shares_address(&self, other: &Route) -> bool {
        match (self, other) {
            (Self::Direct, Self::Direct) => true,
            (Self::Proxy(one), Self::Proxy(two)) => one == two,
            _ => false,
        }
    }

    /// The route of a `proxy` that may be absent: direct without one.
    pub fn through(proxy: Option<ProxyId>) -> Route {
        proxy.map_or(Self::Direct, Self::Proxy)
    }
}

/// A route through the Tor network. It carries no UDP and no IPv6. A running profile keeps its exit as long as the
/// circuit to it lives; the next one is in the same country.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TorRoute {
    /// Country the exit is in. Absent: any; the profile then stays with the country of its first exit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<CountryCode>,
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
    /// Plain WebRTC; only valid on a direct route.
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
