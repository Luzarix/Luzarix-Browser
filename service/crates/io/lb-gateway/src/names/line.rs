//! One lasting connection to the resolver through a route's way out: DNS over HTTPS (RFC 8484) over HTTP/2, so that
//! many questions travel at once in one tunnel.
//!
//! Proxies whose exits are home connections stall and refuse for seconds (2026-12-26: 12 of 60, 3-12 s for one
//! connection, the next one at once). So a connection that takes long gets a second one beside it, as Chrome does with
//! its own, and the first that stands is taken.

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
use tokio::task::JoinSet;

use crate::kill_switch::Cut;
use crate::resolver::Resolver;

const MEDIA: &str = "application/dns-message";
/// The largest DNS message.
const LARGEST: usize = 65_535;
/// How long opening a connection may take, with all its tries: about as long as Chrome waits for a name.
const OPENING: Duration = Duration::from_secs(12);
/// When the next try begins beside the ones that still run.
const BESIDE: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(3),
];
/// When it begins after all of them have failed.
const AFTER_FAILURE: Duration = Duration::from_millis(300);
/// How long an answer may take.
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
    /// Connects to `resolver` through `way`, at its addresses in turn, several tries at once when it takes long; `cut`
    /// ends the connection.
    pub(super) async fn open(
        way: &Arc<dyn Upstream>,
        resolver: &Arc<Resolver>,
        cut: &Cut,
    ) -> io::Result<Line> {
        let mut changed = cut.clone();
        tokio::select! {
            opened = within(OPENING, Line::first_of_several(way, resolver, cut)) => opened,
            () = changed.cut() => Err(io::ErrorKind::ConnectionAborted.into()),
        }
    }

    async fn first_of_several(
        way: &Arc<dyn Upstream>,
        resolver: &Arc<Resolver>,
        cut: &Cut,
    ) -> io::Result<Line> {
        let mut last = io::ErrorKind::NotConnected.into();
        let mut running = JoinSet::new();
        let mut pauses = BESIDE.into_iter();
        for address in resolver.addresses.iter().cycle() {
            let (way, resolver) = (way.clone(), resolver.clone());
            let (address, cut) = (address.clone(), cut.clone());
            running
                .spawn(async move { Line::connect(way.as_ref(), &resolver, &address, cut).await });
            let next = pauses.next();
            let begins = tokio::time::sleep(next.unwrap_or(OPENING));
            tokio::pin!(begins);
            loop {
                tokio::select! {
                    ended = running.join_next(), if !running.is_empty() => match ended {
                        Some(Ok(Ok(line))) => return Ok(line),
                        Some(Ok(Err(error))) => last = error,
                        _ => {}
                    },
                    () = &mut begins => break,
                }
                if running.is_empty() {
                    if next.is_none() {
                        return Err(last);
                    }
                    tokio::time::sleep(AFTER_FAILURE).await;
                    break;
                }
            }
        }
        Err(last)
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

    /// Whether `error`, the end of a question asked at `asked`, is about its name only: the resolver was still waiting
    /// for that name's servers while it answered others.
    pub(super) fn is_fine(&self, error: &io::Error, asked: Instant) -> bool {
        error.kind() == io::ErrorKind::TimedOut
            && self.heard.lock().is_ok_and(|heard| *heard > asked)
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
