//! Settings of the service.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::FilePath;
use crate::methods::engines::choice::EngineChoice;

/// Settings of the service (`service.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ServiceSettings {
    /// How profiles share engine processes. Every profile runs in a process of its own for now, whatever this says.
    #[serde(default)]
    pub host_mode: HostMode,
    /// Profiles per engine host in the pooled mode (reserved, see `host_mode`).
    #[serde(default = "default_pool_size")]
    #[schemars(range(min = 2, max = 32))]
    pub pool_size: u8,
    /// How engine updates are installed.
    #[serde(default)]
    pub engine_updates: UpdatePolicy,
    /// How an installed release reaches the profiles that run on `latest`.
    #[serde(default)]
    pub engine_pace: EnginePace,
    /// Engine of profiles that do not name one at start.
    #[serde(default)]
    pub default_engine: EngineChoice,
    /// Access to the API over WebSocket.
    #[serde(default)]
    pub remote_access: RemoteAccess,
    /// URLs of services that report the caller's IP, asked through a proxy to learn its exit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ip_check_services: Vec<String>,
    /// The DNS-over-HTTPS server that resolves names for profiles without a proxy (and behind SOCKS4 proxies, which
    /// carry no names); the system resolver is never used for profile traffic.
    #[serde(default)]
    pub dns_over_https: DohServer,
    /// The user's own GeoIP database (MaxMind format) instead of the built-in one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geoip_database: Option<FilePath>,
    /// Minutes without clients and running profiles before the service exits; 0 keeps it running.
    #[serde(default = "default_idle_exit")]
    pub idle_exit_minutes: u32,
    /// Google's Widevine module for protected media (`com.widevine.alpha`): the service fetches it from Google's
    /// component update server — it is never shipped with the browser — keeps it up to date and gives it to the engines.
    #[serde(default = "default_on")]
    pub widevine: bool,
    /// Chrome's on-device translation (`Translator`): the service fetches Google's TranslateKit library and the language
    /// packs of the profiles' languages (about 60 MB each) from Google's component update server, as Chrome does, keeps
    /// them up to date and gives them to the engines.
    #[serde(default = "default_on")]
    pub translation_models: bool,
}

impl Default for ServiceSettings {
    fn default() -> Self {
        ServiceSettings {
            host_mode: HostMode::default(),
            pool_size: default_pool_size(),
            engine_updates: UpdatePolicy::default(),
            engine_pace: EnginePace::default(),
            default_engine: EngineChoice::default(),
            remote_access: RemoteAccess::default(),
            ip_check_services: Vec::new(),
            dns_over_https: DohServer::default(),
            geoip_database: None,
            idle_exit_minutes: default_idle_exit(),
            widevine: default_on(),
            translation_models: default_on(),
        }
    }
}

fn default_pool_size() -> u8 {
    8
}

fn default_idle_exit() -> u32 {
    5
}

fn default_on() -> bool {
    true
}

/// A DNS-over-HTTPS server (RFC 8484).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DohServer {
    /// The `https://` URL of its `application/dns-message` endpoint.
    pub url: String,
    /// Its addresses, so that its own name is never resolved by the system (may be empty when the URL names an IP).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<IpAddr>,
}

impl Default for DohServer {
    /// Cloudflare's resolver.
    fn default() -> Self {
        DohServer {
            url: "https://cloudflare-dns.com/dns-query".into(),
            addresses: vec![
                IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)),
                IpAddr::V4(Ipv4Addr::new(1, 0, 0, 1)),
                IpAddr::V6(Ipv6Addr::new(0x2606, 0x4700, 0x4700, 0, 0, 0, 0, 0x1111)),
                IpAddr::V6(Ipv6Addr::new(0x2606, 0x4700, 0x4700, 0, 0, 0, 0, 0x1001)),
            ],
        }
    }
}

/// How profiles share engine processes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HostMode {
    /// Chosen by the service from measurements.
    #[default]
    Auto,
    /// One browser process per profile.
    Isolated,
    /// Up to `pool_size` profiles in one browser process; renderers are never shared (reserved).
    Pooled,
}

/// How engine updates are installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UpdatePolicy {
    /// Downloaded and installed; profiles move to it at their next start.
    #[default]
    Auto,
    /// The user is told (`engine.update_available`) and installs it.
    Notify,
    /// Never checked.
    Off,
}

/// How an installed release reaches the profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EnginePace {
    /// A few profiles first, chosen by their ids, and all of them after some days (the release says how many).
    #[default]
    StepByStep,
    /// Every profile at its next start.
    AtOnce,
}

/// Access to the API over WebSocket. Off until the user turns it on; beyond loopback only with TLS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct RemoteAccess {
    /// On.
    #[serde(default)]
    pub enabled: bool,
    /// Port; absent means a free port chosen at every start of the service (`service.remote_access.status` names it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1))]
    pub port: Option<u16>,
    /// Listen on every IPv4 address of the computer (TLS) instead of loopback only.
    #[serde(default)]
    pub all_interfaces: bool,
    /// Listen on this address of the computer only (TLS unless it is a loopback address); not with `all_interfaces`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<IpAddr>,
    /// Web pages that may connect, by origin (`https://panel.example`, `http://localhost:5173`); any other page is
    /// refused. Programs, which send no `Origin`, are not concerned.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 32))]
    pub origins: Vec<String>,
}
