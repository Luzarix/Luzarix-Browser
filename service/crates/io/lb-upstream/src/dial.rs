//! TCP connections: every address of a host in turn, each within the connect limit.

use std::net::{IpAddr, SocketAddr};

use lb_socks::{Address, Destination};
use tokio::net::TcpStream;

use crate::error::{UpstreamError, UpstreamResult};
use crate::names::{Resolve, addresses};
use crate::timeouts::{Timeouts, within};

/// A connection to `host:port` (an IP address or a name resolved by `names`).
pub async fn dial(
    names: &dyn Resolve,
    host: &str,
    port: u16,
    timeouts: &Timeouts,
) -> UpstreamResult<TcpStream> {
    let ips = within(timeouts.connect, "name resolution", addresses(names, host)).await?;
    dial_ips(&ips, port, timeouts).await
}

/// A connection to a SOCKS destination (names resolved by `names`).
pub async fn dial_destination(
    names: &dyn Resolve,
    target: &Destination,
    timeouts: &Timeouts,
) -> UpstreamResult<TcpStream> {
    match &target.address {
        Address::V4(ip) => dial_ips(&[IpAddr::V4(*ip)], target.port, timeouts).await,
        Address::V6(ip) => dial_ips(&[IpAddr::V6(*ip)], target.port, timeouts).await,
        Address::Domain(name) => dial(names, name, target.port, timeouts).await,
    }
}

/// A connection to the first of `ips` that answers.
pub async fn dial_ips(ips: &[IpAddr], port: u16, timeouts: &Timeouts) -> UpstreamResult<TcpStream> {
    let mut last = None;
    for ip in ips {
        let address = SocketAddr::new(*ip, port);
        match tokio::time::timeout(timeouts.connect, TcpStream::connect(address)).await {
            Ok(Ok(stream)) => {
                stream.set_nodelay(true)?;
                return Ok(stream);
            }
            Ok(Err(e)) => last = Some(UpstreamError::Unreachable(e)),
            Err(_) => last = Some(UpstreamError::Timeout("connection")),
        }
    }
    Err(last.unwrap_or_else(|| UpstreamError::Resolve("no addresses".into())))
}
