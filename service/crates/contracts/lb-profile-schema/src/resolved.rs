//! Values the service resolved for `"auto"` settings, pinned in `state.json`.

use std::net::IpAddr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::device::keyboard::KeyboardLayout;
use crate::geolocation::Coordinates;
use crate::locale::{CountryCode, LanguageList, TimeZoneName};
use crate::network::{ProxyId, Route};
use crate::timestamp::Timestamp;

/// Pinned values of the `"auto"` settings. They travel with the profile and stay while its route does: they are resolved
/// anew when the profile gets another route, or when the route's exit moves to another country or time zone.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Resolved {
    /// When the values were resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Timestamp>,
    /// The proxy they were resolved through; none: without a proxy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<ProxyId>,
    /// They were resolved through the Tor network.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tor: bool,
    /// The exit the values were resolved from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<Exit>,
    /// Languages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub languages: Option<LanguageList>,
    /// Time zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<TimeZoneName>,
    /// Geolocation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geolocation: Option<Coordinates>,
    /// Keyboard layout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyboard: Option<KeyboardLayout>,
    /// WebRTC mode in effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webrtc: Option<WebRtcEffective>,
    /// QUIC in effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quic: Option<bool>,
}

impl Resolved {
    /// The exit the values were resolved from, as long as `route` is the one they were resolved through. An exit in Tor
    /// belongs to every Tor route that does not ask for another country.
    pub fn exit_through(&self, route: &Route) -> Option<&Exit> {
        let exit = self.exit.as_ref()?;
        let same = match route {
            Route::Direct => self.proxy.is_none() && !self.tor,
            Route::Proxy(proxy) => self.proxy.as_ref() == Some(proxy),
            Route::Tor(tor) => {
                self.tor && (tor.country.as_ref()).is_none_or(|country| *country == exit.country)
            }
        };
        same.then_some(exit)
    }
}

/// The exit of the profile's route as seen from the internet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Exit {
    /// Exit IP addresses (IPv4 and, when the proxy has one, IPv6); WebRTC reports these.
    #[schemars(length(min = 1, max = 2))]
    pub ips: Vec<IpAddr>,
    /// Country of the exit IP.
    pub country: CountryCode,
    /// City of the exit IP, when the GeoIP database knows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 128))]
    pub city: Option<String>,
    /// The route carries UDP, and it leaves from the same address as connections do.
    pub udp: bool,
}

/// WebRTC mode in effect after `"auto"` is resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WebRtcEffective {
    /// Real UDP through the proxy.
    ProxyUdp,
    /// TCP only.
    TcpOnly,
    /// No candidates.
    Disabled,
    /// Plain WebRTC without a proxy.
    Direct,
}
