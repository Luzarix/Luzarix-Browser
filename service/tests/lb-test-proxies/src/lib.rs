//! In-process test servers on `127.0.0.1` with random ports: TCP and UDP echo ([`echo`]), HTTP and HTTPS CONNECT
//! ([`http`], [`https`]), SOCKS4 / 4a ([`socks4`]) and SOCKS5 with UDP ASSOCIATE ([`socks5`], [`relay`]) proxies, and a
//! server that accepts and never answers ([`silent`]). Proxies resolve target names with their own table and record
//! every target asked for, so tests can tell where a name was resolved.

#![forbid(unsafe_code)]

pub mod echo;
pub mod http;
#[cfg(windows)]
pub mod https;
pub mod relay;
pub mod serve;
pub mod silent;
pub mod socks4;
pub mod socks5;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use lb_upstream::FixedNames;
use tokio::task::JoinHandle;

/// The certificate of the HTTPS test proxy (`localhost`, `127.0.0.1`, self-signed; test use only).
pub const ROOT_PEM: &[u8] = include_bytes!("../certs/localhost.cert.pem");

/// What a server was asked for, in order.
#[derive(Debug, Clone, Default)]
pub struct Seen(Arc<Mutex<Vec<String>>>);

impl Seen {
    /// Records one request.
    pub fn push(&self, entry: String) {
        if let Ok(mut all) = self.0.lock() {
            all.push(entry);
        }
    }

    /// Everything recorded.
    pub fn all(&self) -> Vec<String> {
        self.0.lock().map(|all| all.clone()).unwrap_or_default()
    }
}

/// A running test server; stops accepting when dropped.
#[derive(Debug)]
pub struct TestServer {
    /// Where it listens.
    pub address: SocketAddr,
    /// What it was asked for.
    pub seen: Seen,
    task: JoinHandle<()>,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// How a test proxy behaves.
#[derive(Debug, Clone, Default)]
pub struct ProxyOptions {
    /// Required user name and password (SOCKS4: the user id).
    pub login: Option<(String, String)>,
    /// The proxy's own resolver of target names.
    pub names: Arc<FixedNames>,
    /// SOCKS5: whether UDP ASSOCIATE is served.
    pub udp: bool,
}
