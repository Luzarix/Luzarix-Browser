//! Connections to a proxy that are logged in already and wait for a target. Reaching the proxy, its greeting and its
//! login take three of the four round trips of a connection through SOCKS5, and a page connects to dozens of hosts:
//! with a few connections waiting, each host costs the last one only. They are opened when the route is used and
//! closed when nobody wants them for a while.

use std::collections::VecDeque;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::net::TcpStream;

use crate::endpoint::Endpoint;
use crate::error::UpstreamResult;
use crate::socks5::negotiate;
use crate::timeouts::within;

/// How long a connection waits: well below the minute after which proxies end an idle one.
const KEPT: Duration = Duration::from_secs(20);

/// The connections waiting at one proxy.
#[derive(Debug)]
pub(crate) struct Ready {
    endpoint: Endpoint,
    /// How many wait while the route is used.
    most: usize,
    waiting: Mutex<VecDeque<(Instant, TcpStream)>>,
    /// Those being opened now.
    coming: AtomicUsize,
}

/// Whether the proxy has neither closed the connection nor said anything on it.
fn is_open(stream: &TcpStream) -> bool {
    matches!(stream.try_read(&mut [0]), Err(e) if e.kind() == io::ErrorKind::WouldBlock)
}

impl Ready {
    pub(crate) fn at(endpoint: Endpoint, most: usize) -> Arc<Ready> {
        Arc::new(Ready {
            endpoint,
            most,
            waiting: Mutex::default(),
            coming: AtomicUsize::new(0),
        })
    }

    fn waiting(&self) -> MutexGuard<'_, VecDeque<(Instant, TcpStream)>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A connection of its own, logged in.
    pub(crate) async fn open(&self) -> UpstreamResult<TcpStream> {
        let mut stream = self.endpoint.dial().await?;
        let login = negotiate(&mut stream, self.endpoint.credentials.as_ref());
        within(self.endpoint.timeouts.handshake, "proxy handshake", login).await?;
        Ok(stream)
    }

    /// The connection that has waited least, and others to follow it.
    pub(crate) fn take(self: &Arc<Self>) -> Option<TcpStream> {
        let taken = {
            let mut waiting = self.waiting();
            std::iter::from_fn(|| waiting.pop_back())
                .find(|(since, stream)| since.elapsed() < KEPT && is_open(stream))
        };
        self.fill();
        taken.map(|(_, stream)| stream)
    }

    /// Opens as many connections as are missing.
    fn fill(self: &Arc<Self>) {
        let there = self.waiting().len() + self.coming.load(Ordering::Acquire);
        for _ in there..self.most {
            self.coming.fetch_add(1, Ordering::AcqRel);
            let ready = self.clone();
            tokio::spawn(async move {
                let opened = ready.open().await;
                if let Ok(stream) = opened {
                    ready.waiting().push_back((Instant::now(), stream));
                }
                ready.coming.fetch_sub(1, Ordering::AcqRel);
                // Not the route's: when it ends, so do its connections.
                let ready = {
                    let weak = Arc::downgrade(&ready);
                    drop(ready);
                    weak
                };
                tokio::time::sleep(KEPT).await;
                if let Some(ready) = ready.upgrade() {
                    ready.waiting().retain(|(since, _)| since.elapsed() < KEPT);
                }
            });
        }
    }
}
