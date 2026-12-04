//! What every proxy connector knows: where the proxy is, how to log in and how to reach it.

use std::fmt;
use std::sync::Arc;

use tokio::net::TcpStream;

use crate::dial::dial;
use crate::error::UpstreamResult;
use crate::names::Resolve;
use crate::timeouts::Timeouts;

/// A user name and a password (never printed).
#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    /// User name.
    pub username: String,
    /// Password (may be empty).
    pub password: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("username", &self.username)
            .field("password", &"<hidden>")
            .finish()
    }
}

/// A proxy server.
#[derive(Debug, Clone)]
pub struct Endpoint {
    /// Host name or address (IPv6 without brackets).
    pub host: String,
    /// Port.
    pub port: u16,
    /// Login, when the proxy wants one.
    pub credentials: Option<Credentials>,
    /// Resolver of the proxy server's name.
    pub names: Arc<dyn Resolve>,
    /// Resolver of target names where the protocol carries none (SOCKS4).
    pub targets: Arc<dyn Resolve>,
    /// Time limits.
    pub timeouts: Timeouts,
}

impl Endpoint {
    /// A TCP connection to the proxy server.
    pub async fn dial(&self) -> UpstreamResult<TcpStream> {
        dial(self.names.as_ref(), &self.host, self.port, &self.timeouts).await
    }
}
