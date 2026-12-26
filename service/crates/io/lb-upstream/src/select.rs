//! The connector of a proxy address, or the direct one.

use std::sync::Arc;

use lb_api::methods::proxies::info::ProxyProtocol;

use crate::direct::Direct;
use crate::endpoint::{Credentials, Endpoint};
use crate::error::UpstreamResult;
use crate::http_connect::HttpConnect;
use crate::names::{Resolve, SystemNames, Unresolvable};
use crate::proxy_url::ProxyAddress;
use crate::socks4::Socks4;
use crate::socks5::Socks5;
use crate::timeouts::Timeouts;
use crate::{Upstream, tls};

/// How connectors reach the internet.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Resolver of proxy servers' names.
    pub servers: Arc<dyn Resolve>,
    /// Resolver of target names: in direct mode and behind SOCKS4 (other proxies get names unresolved).
    pub targets: Arc<dyn Resolve>,
    /// Time limits.
    pub timeouts: Timeouts,
    /// Roots trusted for HTTPS proxies besides the system's (PEM).
    pub extra_roots: Vec<Vec<u8>>,
    /// How many connections to a SOCKS5 proxy wait logged in for the next targets while it is used.
    pub ready: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            servers: Arc::new(SystemNames),
            targets: Arc::new(Unresolvable),
            timeouts: Timeouts::default(),
            extra_roots: Vec::new(),
            ready: 0,
        }
    }
}

/// The connector of the proxy at `address`.
pub fn for_proxy(address: &ProxyAddress, settings: &Settings) -> UpstreamResult<Arc<dyn Upstream>> {
    let endpoint = Endpoint {
        host: address.host.clone(),
        port: address.port,
        credentials: address.username.as_ref().map(|username| Credentials {
            username: username.clone(),
            password: address.password.clone().unwrap_or_default(),
        }),
        names: settings.servers.clone(),
        targets: settings.targets.clone(),
        timeouts: settings.timeouts,
    };
    Ok(match address.protocol {
        ProxyProtocol::Http => Arc::new(HttpConnect::new(endpoint, None)),
        ProxyProtocol::Https => {
            let tls = tls::connector(&settings.extra_roots)?;
            Arc::new(HttpConnect::new(endpoint, Some(tls)))
        }
        ProxyProtocol::Socks4 => Arc::new(Socks4::new(endpoint, false)),
        ProxyProtocol::Socks4a => Arc::new(Socks4::new(endpoint, true)),
        ProxyProtocol::Socks5 => Arc::new(Socks5::new(endpoint, settings.ready)),
    })
}

/// The connector without a proxy.
pub fn direct(settings: &Settings) -> Arc<dyn Upstream> {
    Arc::new(Direct::new(settings.targets.clone(), settings.timeouts))
}
