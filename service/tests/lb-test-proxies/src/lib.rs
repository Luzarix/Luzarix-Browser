//! In-process test servers on `127.0.0.1` with random ports: TCP and UDP echo ([`echo`]), HTTP and HTTPS CONNECT
//! ([`http`], [`https`]), SOCKS4 / 4a ([`socks4`]) and SOCKS5 with UDP ASSOCIATE ([`socks5`], [`relay`]) proxies, a
//! server that accepts and never answers ([`silent`]), a QUIC echo server and client ([`quic`]) and a DNS-over-HTTPS
//! server ([`doh`]), a "what is my IP" service ([`ip_echo`]) and a Tor network ([`tor`]). Proxies resolve target names with their own table and record
//! every target asked for, so tests can tell where a name was resolved. A site behind a proxy has the address [`FAR`]:
//! the gateway asks no proxy for this computer.

#![forbid(unsafe_code)]

#[cfg(windows)]
pub mod doh;
pub mod echo;
pub mod http;
#[cfg(windows)]
pub mod https;
#[cfg(windows)]
pub mod identity;
pub mod ip_echo;
#[cfg(windows)]
pub mod quic;
pub mod relay;
pub mod serve;
pub mod silent;
pub mod socks4;
pub mod socks5;
pub mod tor;

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use lb_upstream::FixedNames;
use tokio::task::JoinHandle;

/// The address of a site far away, out of the range kept for documentation (RFC 5737): the test proxies reach it on
/// this computer.
pub const FAR: Ipv4Addr = Ipv4Addr::new(203, 0, 113, 80);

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
    /// SOCKS5: how many UDP associations it still ends after their first answer.
    pub short_udp: Arc<AtomicUsize>,
    /// SOCKS5: how many connections it still answers with "host unreachable", as a proxy that lost its exit.
    pub refusals: Arc<AtomicUsize>,
    /// SOCKS5: how many connections it still takes and never answers.
    pub stalls: Arc<AtomicUsize>,
}

/// Whether `counter` had one left, which is taken.
pub(crate) fn one_less(counter: &AtomicUsize) -> bool {
    counter
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1))
        .is_ok()
}
