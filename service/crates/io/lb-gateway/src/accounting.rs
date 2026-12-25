//! Traffic per route: bytes each way, sessions open, opened and refused. Counting is a relaxed atomic add per
//! read or write of the copy loop; nothing allocates.

use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::exit_move::Pulse;

/// The counters of a route.
#[derive(Debug, Default)]
pub struct Traffic {
    sent: AtomicU64,
    received: AtomicU64,
    open: AtomicU64,
    opened: AtomicU64,
    refused: AtomicU64,
    udp_refused: AtomicU64,
}

/// The counters at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TrafficSnapshot {
    /// Bytes from the engine to the internet.
    pub sent: u64,
    /// Bytes from the internet to the engine.
    pub received: u64,
    /// Sessions open now.
    pub open: u64,
    /// Sessions opened so far.
    pub opened: u64,
    /// Sessions refused (blocked route or failing upstream).
    pub refused: u64,
    /// UDP associations refused (an upstream without UDP, a blocked route or a failing upstream).
    pub udp_refused: u64,
}

impl Traffic {
    /// The counters now.
    pub fn snapshot(&self) -> TrafficSnapshot {
        TrafficSnapshot {
            sent: self.sent.load(Ordering::Relaxed),
            received: self.received.load(Ordering::Relaxed),
            open: self.open.load(Ordering::Relaxed),
            opened: self.opened.load(Ordering::Relaxed),
            refused: self.refused.load(Ordering::Relaxed),
            udp_refused: self.udp_refused.load(Ordering::Relaxed),
        }
    }

    /// Counts a refused session.
    pub fn refuse(&self) {
        self.refused.fetch_add(1, Ordering::Relaxed);
    }

    /// Counts a refused UDP association.
    pub fn refuse_udp(&self) {
        self.udp_refused.fetch_add(1, Ordering::Relaxed);
    }

    /// Counts an opened session; it stays open while the guard lives.
    pub fn open(&self) -> OpenSession<'_> {
        self.opened.fetch_add(1, Ordering::Relaxed);
        self.open.fetch_add(1, Ordering::Relaxed);
        OpenSession(self)
    }
}

impl lb_udp_relay::Meter for Traffic {
    fn sent(&self, bytes: u64) {
        self.sent.fetch_add(bytes, Ordering::Relaxed);
    }

    fn received(&self, bytes: u64) {
        self.received.fetch_add(bytes, Ordering::Relaxed);
    }
}

/// An open session of a route.
#[derive(Debug)]
pub struct OpenSession<'a>(&'a Traffic);

impl Drop for OpenSession<'_> {
    fn drop(&mut self) {
        self.0.open.fetch_sub(1, Ordering::Relaxed);
    }
}

/// The engine's side of a session: what is read from it is sent, what is written to it is received.
#[derive(Debug)]
pub struct Counted<'a, S> {
    inner: S,
    traffic: &'a Traffic,
    pulse: &'a Pulse,
}

impl<'a, S> Counted<'a, S> {
    /// Counts the traffic of `inner` into `traffic`; `pulse` beats with it.
    pub fn new(inner: S, traffic: &'a Traffic, pulse: &'a Pulse) -> Counted<'a, S> {
        Counted {
            inner,
            traffic,
            pulse,
        }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Counted<'_, S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buf.filled().len();
        let polled = Pin::new(&mut self.inner).poll_read(cx, buf);
        if let Poll::Ready(Ok(())) = polled {
            let read = (buf.filled().len() - before) as u64;
            self.traffic.sent.fetch_add(read, Ordering::Relaxed);
            self.pulse.beat();
        }
        polled
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Counted<'_, S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let polled = Pin::new(&mut self.inner).poll_write(cx, buf);
        if let Poll::Ready(Ok(written)) = polled {
            self.traffic
                .received
                .fetch_add(written as u64, Ordering::Relaxed);
            self.pulse.beat();
        }
        polled
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}
