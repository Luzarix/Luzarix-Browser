//! Moving datagrams between the engine and the upstream association until the association ends: the engine closes
//! its control connection, the upstream ends its association, or no datagram passed for the idle time.

use std::time::Duration;

use lb_upstream::UdpAssociation;
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::time::Instant;

use crate::Meter;
use crate::engine_side::EngineSide;

/// The largest datagram relayed (a UDP payload plus the longest SOCKS5 header).
const DATAGRAM: usize = 65_536 + 262;

/// Why an association ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifetime {
    /// The engine closed its control connection.
    EngineClosed,
    /// The upstream ended its association.
    UpstreamClosed,
    /// No datagram either way for the idle time.
    Idle,
    /// Sending or receiving failed.
    Failed,
}

/// Relays until the association ends. Buffers are allocated once per association.
pub async fn pump(
    control: &mut TcpStream,
    mut engine: EngineSide,
    upstream: UdpAssociation,
    meter: &dyn Meter,
    idle: Duration,
) -> Lifetime {
    let mut outgoing = vec![0u8; DATAGRAM];
    let mut incoming = vec![0u8; DATAGRAM];
    let mut scratch = Vec::with_capacity(DATAGRAM);
    let mut sink = [0u8; 64];
    let timer = tokio::time::sleep(idle);
    tokio::pin!(timer);
    loop {
        tokio::select! {
            read = control.read(&mut sink) => {
                if matches!(read, Ok(0) | Err(_)) {
                    return Lifetime::EngineClosed;
                }
            }
            () = upstream.closed() => return Lifetime::UpstreamClosed,
            () = &mut timer => return Lifetime::Idle,
            got = engine.recv(&mut outgoing) => {
                let Ok((target, payload)) = got else { return Lifetime::Failed };
                let size = payload.len() as u64;
                if upstream.send(&target, &outgoing[payload], &mut scratch).await.is_ok() {
                    meter.sent(size);
                }
                timer.as_mut().reset(Instant::now() + idle);
            }
            got = upstream.recv(&mut incoming) => {
                let Ok((source, payload)) = got else { return Lifetime::Failed };
                let size = payload.len() as u64;
                if engine.send(&source, &incoming[payload], &mut scratch).await.is_err() {
                    return Lifetime::Failed;
                }
                meter.received(size);
                timer.as_mut().reset(Instant::now() + idle);
            }
        }
    }
}
