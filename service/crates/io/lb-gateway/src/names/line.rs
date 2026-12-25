//! One lasting connection to the resolver through a route's way out: DNS over HTTPS (RFC 8484) over HTTP/2, so that
//! many questions travel at once in one tunnel.

use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper::client::conn::http2::{self, SendRequest};
use hyper::header::{ACCEPT, CONTENT_TYPE};
use hyper::{Request, StatusCode};
use hyper_util::rt::{TokioExecutor, TokioIo};
use lb_socks::Destination;
use lb_upstream::{Upstream, tls};

use crate::kill_switch::Cut;
use crate::resolver::Resolver;

const MEDIA: &str = "application/dns-message";
/// The largest DNS message.
const LARGEST: usize = 65_535;
/// How long one try may take: the connection, and an answer on it.
const PATIENCE: Duration = Duration::from_secs(5);
/// The same on a connection nothing was heard of for [`QUIET`]: a proxy may have dropped it without a word.
const DOUBT: Duration = Duration::from_secs(2);
const QUIET: Duration = Duration::from_secs(15);

/// An open connection.
#[derive(Debug, Clone)]
pub(super) struct Line {
    sender: SendRequest<Full<Bytes>>,
    heard: Arc<std::sync::Mutex<Instant>>,
}

fn failed(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(error.to_string())
}

/// `work` within `limit`.
async fn within<T>(limit: Duration, work: impl Future<Output = io::Result<T>>) -> io::Result<T> {
    tokio::time::timeout(limit, work)
        .await
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
}

impl Line {
    /// Connects to `resolver` at `address` through `way`; `cut` ends the connection.
    pub(super) async fn open(
        way: &dyn Upstream,
        resolver: &Resolver,
        address: &Destination,
        cut: Cut,
    ) -> io::Result<Line> {
        within(PATIENCE, Line::connect(way, resolver, address, cut)).await
    }

    async fn connect(
        way: &dyn Upstream,
        resolver: &Resolver,
        address: &Destination,
        mut cut: Cut,
    ) -> io::Result<Line> {
        let tunnel = way.connect(address).await.map_err(failed)?;
        let secured = tls::http2_connector(&resolver.extra_roots)
            .map_err(failed)?
            .connect(&resolver.name, tunnel)
            .await
            .map_err(failed)?;
        let (sender, connection) = http2::Builder::new(TokioExecutor::new())
            .handshake(TokioIo::new(secured))
            .await
            .map_err(failed)?;
        tokio::spawn(async move {
            tokio::select! {
                _ = connection => {}
                () = cut.cut() => {}
            }
        });
        let heard = Arc::new(std::sync::Mutex::new(Instant::now()));
        Ok(Line { sender, heard })
    }

    /// Whether the connection has ended.
    pub(super) fn is_over(&self) -> bool {
        self.sender.is_closed()
    }

    /// Whether `other` is the same connection.
    pub(super) fn is(&self, other: &Line) -> bool {
        Arc::ptr_eq(&self.heard, &other.heard)
    }

    /// The resolver's answer to `query`.
    pub(super) async fn ask(&self, resolver: &Resolver, query: &[u8]) -> io::Result<Vec<u8>> {
        let quiet = self.heard.lock().is_ok_and(|heard| heard.elapsed() > QUIET);
        let limit = if quiet { DOUBT } else { PATIENCE };
        let answer = within(limit, self.exchange(resolver, query)).await?;
        if let Ok(mut heard) = self.heard.lock() {
            *heard = Instant::now();
        }
        Ok(answer)
    }

    async fn exchange(&self, resolver: &Resolver, query: &[u8]) -> io::Result<Vec<u8>> {
        let request = Request::post(format!("https://{}{}", resolver.name, resolver.path))
            .header(CONTENT_TYPE, MEDIA)
            .header(ACCEPT, MEDIA)
            .body(Full::new(Bytes::copy_from_slice(query)))
            .map_err(failed)?;
        let response = self
            .sender
            .clone()
            .send_request(request)
            .await
            .map_err(failed)?;
        if response.status() != StatusCode::OK {
            return Err(failed(format!("the resolver says {}", response.status())));
        }
        let body = Limited::new(response.into_body(), LARGEST).collect().await;
        Ok(body.map_err(failed)?.to_bytes().to_vec())
    }
}
