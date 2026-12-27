//! TCP connections: every address of a host in turn, each within the connect limit.

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use lb_platform::sockets;
use lb_socks::{Address, Destination};
use socket2::{SockRef, TcpKeepalive};
use tokio::net::{TcpSocket, TcpStream};

use crate::error::{UpstreamError, UpstreamResult};
use crate::names::{Resolve, addresses};
use crate::timeouts::{Timeouts, within};

/// How often a quiet connection is asked whether it is still there, as Chrome asks its own. Routers forget a connection
/// that says nothing for some minutes; the engine's own questions reach the gateway only, which is always there.
const KEEP_ALIVE: Duration = Duration::from_secs(45);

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
                keep_alive(&stream)?;
                return Ok(stream);
            }
            Ok(Err(e)) => last = Some(UpstreamError::Unreachable(e)),
            Err(_) => last = Some(UpstreamError::Timeout("connection")),
        }
    }
    Err(last.unwrap_or_else(|| UpstreamError::Resolve("no addresses".into())))
}

fn keep_alive(stream: &TcpStream) -> io::Result<()> {
    let every = TcpKeepalive::new()
        .with_time(KEEP_ALIVE)
        .with_interval(KEEP_ALIVE);
    SockRef::from(stream).set_tcp_keepalive(&every)
}

/// One connection. A closed port of this computer answers at once, as to Chrome's own sockets: a page can time it.
async fn connect(address: SocketAddr) -> io::Result<TcpStream> {
    if !address.ip().to_canonical().is_loopback() {
        return from_random_port(address).await;
    }
    let socket = unbound(address)?;
    // Without it the same answer comes, only later.
    let _ = sockets::take_first_refusal(&socket);
    socket.connect(address).await
}

/// A connection from a random port, as Chrome's own: a site sees the ports of a profile without a proxy, and one after
/// another they are not Chrome's.
async fn from_random_port(address: SocketAddr) -> io::Result<TcpStream> {
    let socket = unbound(address)?;
    let _ = sockets::take_random_port(SockRef::from(&socket));
    match socket.connect(address).await {
        Err(error) if sockets::is_refusal_of_port(&error) => TcpStream::connect(address).await,
        done => done,
    }
}

fn unbound(address: SocketAddr) -> io::Result<TcpSocket> {
    match address {
        SocketAddr::V4(_) => TcpSocket::new_v4(),
        SocketAddr::V6(_) => TcpSocket::new_v6(),
    }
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
    async fn connections_do_not_leave_from_one_port_after_another() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a free port");
        let address = listener.local_addr().expect("address");
        let mut open = Vec::new();
        for _ in 0..10 {
            open.push(from_random_port(address).await.expect("connection"));
        }
        let ports = open
            .iter()
            .map(|stream| stream.local_addr().expect("address").port());
        let ports: Vec<u16> = ports.collect();
        let neighbours = ports.windows(2).filter(|two| two[0].abs_diff(two[1]) < 9);
        assert!(neighbours.count() < 3, "{ports:?}");
    }

    #[tokio::test]
    async fn an_open_port_is_reached_and_asked_whether_it_is_there() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a free port");
        let address = listener.local_addr().expect("address");
        let (ips, timeouts) = ([address.ip()], Timeouts::default());
        let (stream, _) =
            tokio::join!(dial_ips(&ips, address.port(), &timeouts), listener.accept());
        let stream = stream.expect("connection");
        assert_eq!(stream.peer_addr().expect("peer"), address);
        assert!(SockRef::from(&stream).keepalive().expect("option"));
    }
}
