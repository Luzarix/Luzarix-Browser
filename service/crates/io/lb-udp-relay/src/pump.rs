//! Moving datagrams between the engine and the upstream association until the association ends: the engine closes
//! its control connection, the upstream ends its association, or no datagram passed for the idle time.

use std::io;
use std::time::Duration;

use lb_socks::Destination;
use lb_upstream::UdpAssociation;
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::time::{Instant, timeout};

use crate::Meter;
use crate::engine_side::EngineSide;

/// The largest datagram relayed (a UDP payload plus the longest SOCKS5 header).
const DATAGRAM: usize = 65_536 + 262;

/// How long to look for datagrams that came with the end of the upstream's association.
const LAST: Duration = Duration::from_millis(20);

/// Why an association ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifetime {
    /// The engine closed its control connection.
    EngineClosed,
    /// The upstream ended its association.
    UpstreamClosed {
        /// Datagrams had come back through it.
        answered: bool,
    },
    /// No datagram either way for the idle time.
    Idle,
    /// Receiving from the engine or sending to it failed.
    Failed,
}

/// Relays until the association ends. Buffers are allocated once per call.
pub async fn pump(
    control: &mut TcpStream,
    engine: &mut EngineSide,
    upstream: &UdpAssociation,
    meter: &dyn Meter,
    idle: Duration,
) -> Lifetime {
    let mut outgoing = vec![0u8; DATAGRAM];
    let mut incoming = vec![0u8; DATAGRAM];
    let mut scratch = Vec::with_capacity(DATAGRAM);
    let mut sink = [0u8; 64];
    let mut answered = false;
    let timer = tokio::time::sleep(idle);
    tokio::pin!(timer);
    loop {
        tokio::select! {
            read = control.read(&mut sink) => {
                if matches!(read, Ok(0) | Err(_)) {
                    return Lifetime::EngineClosed;
                }
            }
            () = upstream.closed() => {
                // What it sent before it ended comes with the end, in either order.
                while let Ok(Ok((source, payload))) = timeout(LAST, upstream.recv(&mut incoming)).await {
                    let payload = &incoming[payload];
                    if hand_over(engine, meter, &source, payload, &mut scratch).await.is_err() {
                        return Lifetime::Failed;
                    }
                    answered = true;
                }
                return Lifetime::UpstreamClosed { answered };
            }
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
                // The system reports a relay port that is gone here.
                let Ok((source, payload)) = got else { return Lifetime::UpstreamClosed { answered } };
                let payload = &incoming[payload];
                if hand_over(engine, meter, &source, payload, &mut scratch).await.is_err() {
                    return Lifetime::Failed;
                }
                answered = true;
                timer.as_mut().reset(Instant::now() + idle);
            }
        }
    }
}

/// Gives the engine a datagram of `source` and counts it.
async fn hand_over(
    engine: &EngineSide,
    meter: &dyn Meter,
    source: &Destination,
    payload: &[u8],
    scratch: &mut Vec<u8>,
) -> io::Result<()> {
    engine.send(source, payload, scratch).await?;
    meter.received(payload.len() as u64);
    Ok(())
}
