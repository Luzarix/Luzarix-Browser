//! Network settings as they are written: the route is one of two members, `proxy` or `tor`, or none of them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ContentBlocking, Network, ProxyId, QuicMode, Route, TorRoute, WebRtcMode};

/// Network settings of a profile. Without `proxy` and without `tor` connections leave directly, through the service's
/// gateway.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "Network")]
pub(super) struct Written {
    /// The proxy (an entry of the service's proxy list); not together with `tor`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proxy: Option<ProxyId>,
    /// The way through the Tor network (`{}`: an exit in any country); not together with `proxy`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tor: Option<TorRoute>,
    /// What WebRTC shows to sites.
    #[serde(default)]
    webrtc: WebRtcMode,
    /// QUIC (HTTP/3).
    #[serde(default)]
    quic: QuicMode,
    /// Optional blocking of heavy content to save traffic (pages may behave differently).
    #[serde(default)]
    blocking: ContentBlocking,
}

impl TryFrom<Written> for Network {
    type Error = &'static str;

    fn try_from(written: Written) -> Result<Network, Self::Error> {
        let route = match (written.proxy, written.tor) {
            (None, None) => Route::Direct,
            (Some(proxy), None) => Route::Proxy(proxy),
            (None, Some(tor)) => Route::Tor(tor),
            (Some(_), Some(_)) => {
                return Err("a profile goes through a proxy or through Tor, not through both");
            }
        };
        if route.tor().is_some() && written.webrtc == WebRtcMode::Direct {
            return Err("WebRTC cannot go past Tor");
        }
        Ok(Network {
            route,
            webrtc: written.webrtc,
            quic: written.quic,
            blocking: written.blocking,
        })
    }
}

impl From<Network> for Written {
    fn from(network: Network) -> Written {
        let (proxy, tor) = match network.route {
            Route::Direct => (None, None),
            Route::Proxy(proxy) => (Some(proxy), None),
            Route::Tor(tor) => (None, Some(tor)),
        };
        Written {
            proxy,
            tor,
            webrtc: network.webrtc,
            quic: network.quic,
            blocking: network.blocking,
        }
    }
}
