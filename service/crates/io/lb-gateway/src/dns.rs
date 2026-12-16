//! The DNS endpoint of a route (ADR 0006): Chrome's own DNS client asks it like any name server, on `127.0.0.1`.
//! Each query goes unchanged through the route's way out to a public resolver over DNS over HTTPS (RFC 8484, port
//! 443 — plain DNS on port 53 is blocked on many networks and proxies), so it works on every route, with or without
//! UDP, and the resolver sees the way out's address, as for a device behind it. Answers come back unchanged; one that
//! does not fit the UDP reply gets the TC bit and Chrome asks again over TCP (RFC 7766 framing), answered the same
//! way.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use lb_socks::{Address, Destination};
use lb_upstream::Upstream;
use lb_upstream::tls::connector;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::task::JoinHandle;

use crate::route::{Route, Way};

/// The DNS over HTTPS resolver queries go to (through the route): a public one, as many devices use.
pub const RESOLVER: Destination = Destination {
    address: Address::V4(Ipv4Addr::new(1, 1, 1, 1)),
    port: 443,
};
/// The resolver's TLS name and path.
const RESOLVER_NAME: &str = "cloudflare-dns.com";
const RESOLVER_PATH: &str = "/dns-query";
/// Largest UDP answer sent back whole (Chrome's EDNS buffer); larger ones are truncated with TC.
const UDP_ANSWER_LIMIT: usize = 1232;

/// A route's DNS endpoint: UDP and TCP on one `127.0.0.1` port; stops when dropped.
#[derive(Debug)]
pub struct DnsEndpoint {
    address: SocketAddr,
    tasks: Vec<JoinHandle<()>>,
}

impl DnsEndpoint {
    /// Where the engine's DNS client sends its queries.
    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

impl Drop for DnsEndpoint {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

/// How many ports are tried for the pair: the TCP twin of a free UDP port may be taken by another socket.
const PORT_ATTEMPTS: usize = 16;

/// Runs `attempt` until it succeeds, at most `times` times; the last error when none does.
async fn retried<T, F, Fut>(times: usize, mut attempt: F) -> io::Result<T>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = io::Result<T>>,
{
    let mut last = io::Error::other("no attempt was made");
    for _ in 0..times {
        match attempt().await {
            Ok(done) => return Ok(done),
            Err(error) => last = error,
        }
    }
    Err(last)
}

/// A UDP socket and a TCP listener on the same free `127.0.0.1` port.
async fn bind_pair() -> io::Result<(Arc<UdpSocket>, TcpListener, SocketAddr)> {
    let udp = Arc::new(UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await?);
    let address = udp.local_addr()?;
    let tcp = TcpListener::bind(address).await?;
    Ok((udp, tcp, address))
}

/// Opens the DNS endpoint of `route`.
pub async fn open(route: Arc<Route>) -> io::Result<DnsEndpoint> {
    let (udp, tcp, address) = retried(PORT_ATTEMPTS, bind_pair).await?;
    let tasks = vec![
        tokio::spawn(serve_udp(udp, route.clone())),
        tokio::spawn(serve_tcp(tcp, route)),
    ];
    Ok(DnsEndpoint { address, tasks })
}

async fn serve_udp(socket: Arc<UdpSocket>, route: Arc<Route>) {
    let mut buffer = vec![0u8; 4096];
    while let Ok((size, from)) = socket.recv_from(&mut buffer).await {
        let query = buffer[..size].to_vec();
        let (socket, route) = (socket.clone(), route.clone());
        tokio::spawn(async move {
            if let Ok(answer) = ask(&route, &query).await {
                let _ = socket.send_to(&fit_udp(answer), from).await;
            }
        });
    }
}

async fn serve_tcp(listener: TcpListener, route: Arc<Route>) {
    while let Ok((engine, _)) = listener.accept().await {
        let route = route.clone();
        tokio::spawn(async move {
            let _ = pipe_tcp(engine, &route).await;
        });
    }
}

fn upstream(route: &Route) -> io::Result<Arc<dyn Upstream>> {
    match route.way() {
        Way::Upstream(upstream) => Ok(upstream),
        Way::Blocked(why) => Err(io::Error::new(io::ErrorKind::PermissionDenied, why)),
    }
}

/// One query through the route over DNS over HTTPS; the answer message.
async fn ask(route: &Route, query: &[u8]) -> io::Result<Vec<u8>> {
    let tunnel = upstream(route)?
        .connect(&RESOLVER)
        .await
        .map_err(|e| io::Error::other(e.to_string()))?;
    let tls = connector(&[]).map_err(|e| io::Error::other(e.to_string()))?;
    let mut stream = tls
        .connect(RESOLVER_NAME, tunnel)
        .await
        .map_err(io::Error::other)?;
    let head = format!(
        "POST {RESOLVER_PATH} HTTP/1.1\r\nHost: {RESOLVER_NAME}\r\nContent-Type: application/dns-message\r\n\
         Accept: application/dns-message\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        query.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(query).await?;
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await?;
    body(&response)
}

/// The body of a whole HTTP/1.1 response with status 200 and a Content-Length.
fn body(response: &[u8]) -> io::Result<Vec<u8>> {
    let bad = || io::Error::new(io::ErrorKind::InvalidData, "not a DNS over HTTPS answer");
    let end = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(bad)?;
    let head = std::str::from_utf8(&response[..end]).map_err(|_| bad())?;
    if !head.starts_with("HTTP/1.1 200") {
        return Err(bad());
    }
    let length = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())?
        })
        .ok_or_else(bad)?;
    response
        .get(end + 4..end + 4 + length)
        .map(<[u8]>::to_vec)
        .ok_or_else(bad)
}

/// An answer for UDP: whole, or its header and question with the TC bit when it is too large.
fn fit_udp(mut answer: Vec<u8>) -> Vec<u8> {
    if answer.len() <= UDP_ANSWER_LIMIT || answer.len() < 12 {
        return answer;
    }
    answer[2] |= 0x02;
    // No answer, authority or additional records: the client asks again over TCP.
    answer[6..12].fill(0);
    let question_end = question_end(&answer).unwrap_or(12);
    answer.truncate(question_end);
    answer
}

/// Where the (single) question of a DNS message ends.
fn question_end(message: &[u8]) -> Option<usize> {
    let mut at = 12;
    loop {
        let label = usize::from(*message.get(at)?);
        at += 1;
        if label == 0 {
            break;
        }
        at += label;
    }
    let end = at + 4;
    (end <= message.len()).then_some(end)
}

/// DNS over TCP from the engine: each length-prefixed query answered through the route.
async fn pipe_tcp(mut engine: TcpStream, route: &Route) -> io::Result<()> {
    loop {
        let mut prefix = [0u8; 2];
        if engine.read_exact(&mut prefix).await.is_err() {
            return Ok(());
        }
        let mut query = vec![0u8; usize::from(u16::from_be_bytes(prefix))];
        engine.read_exact(&mut query).await?;
        let answer = ask(route, &query).await?;
        let length = u16::try_from(answer.len()).map_err(io::Error::other)?;
        engine.write_all(&length.to_be_bytes()).await?;
        engine.write_all(&answer).await?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(question: &[u8], extra: usize) -> Vec<u8> {
        let mut out = vec![0x12, 0x34, 0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 0];
        out.extend_from_slice(question);
        out.extend(std::iter::repeat_n(0xAA, extra));
        out
    }

    #[tokio::test]
    async fn a_port_whose_twin_is_taken_is_given_up_for_another() {
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let done = retried(5, || async {
            let call = calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if call < 3 {
                Err(io::Error::from(io::ErrorKind::AddrInUse))
            } else {
                Ok(call)
            }
        })
        .await;
        assert_eq!(done.expect("the fourth try"), 3);
        let never: io::Result<()> = retried(2, || async {
            Err(io::Error::from(io::ErrorKind::AddrInUse))
        })
        .await;
        assert_eq!(
            never.expect_err("none works").kind(),
            io::ErrorKind::AddrInUse
        );
    }

    #[tokio::test]
    async fn the_pair_shares_one_port() {
        let (_udp, tcp, address) = bind_pair().await.expect("a pair");
        assert_eq!(tcp.local_addr().expect("address"), address);
    }

    #[test]
    fn the_body_of_a_doh_answer_is_read_by_its_length() {
        let response =
            b"HTTP/1.1 200 OK\r\ncontent-type: application/dns-message\r\nContent-Length: 3\r\n\r\nabcde";
        assert_eq!(body(response).expect("body"), b"abc");
        assert!(body(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n").is_err());
    }

    #[test]
    fn small_answers_stay_whole() {
        let answer = message(b"\x07example\x03com\x00\x00\x01\x00\x01", 16);
        assert_eq!(fit_udp(answer.clone()), answer);
    }

    #[test]
    fn large_answers_keep_the_question_and_get_the_tc_bit() {
        let question = b"\x07example\x03com\x00\x00\x41\x00\x01";
        let fitted = fit_udp(message(question, 2000));
        assert_eq!(fitted.len(), 12 + question.len());
        assert_eq!(fitted[2] & 0x02, 0x02);
        assert_eq!(&fitted[6..12], &[0; 6]);
        assert_eq!(&fitted[12..], question);
    }
}
