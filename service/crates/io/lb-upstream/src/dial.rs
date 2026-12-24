//! TCP connections: every address of a host in turn, each within the connect limit.

use std::io;
use std::net::{IpAddr, SocketAddr};

use lb_socks::{Address, Destination};
use tokio::net::{TcpSocket, TcpStream};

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
        match tokio::time::timeout(timeouts.connect, connect(address)).await {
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

/// One connection. A closed port of this computer answers at once, as to Chrome's own sockets: a page can time it.
async fn connect(address: SocketAddr) -> io::Result<TcpStream> {
    if !address.ip().to_canonical().is_loopback() {
        return TcpStream::connect(address).await;
    }
    let socket = match address {
        SocketAddr::V4(_) => TcpSocket::new_v4()?,
        SocketAddr::V6(_) => TcpSocket::new_v6()?,
    };
    // Without it the same answer comes, only later.
    let _ = lb_platform::sockets::take_first_refusal(&socket);
    socket.connect(address).await
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    /// A port of `host` nobody listens on any more.
    fn closed(host: &str) -> SocketAddr {
        let listener = std::net::TcpListener::bind((host, 0)).expect("a free port");
        listener.local_addr().expect("address")
    }

    #[tokio::test]
    async fn a_closed_port_of_this_computer_answers_at_once() {
        for host in ["127.0.0.1", "::1"] {
            let address = closed(host);
            let begun = Instant::now();
            let error = connect(address).await.expect_err("nobody listens");
            assert_eq!(error.kind(), io::ErrorKind::ConnectionRefused, "{host}");
            let took = begun.elapsed();
            assert!(took < Duration::from_millis(500), "{host}: {took:?}");
        }
    }

    #[tokio::test]
    async fn an_open_port_of_this_computer_is_reached() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a free port");
        let address = listener.local_addr().expect("address");
        let (stream, _) = tokio::join!(connect(address), listener.accept());
        assert_eq!(
            stream.expect("connection").peer_addr().expect("peer"),
            address
        );
    }
}
