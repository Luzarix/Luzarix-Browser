//! The DNS endpoint of a route (ADR 0006): Chrome's own DNS client asks it like any name server, on `127.0.0.1`.
//! Each query goes unchanged through the route's way out to a public resolver over DNS over HTTPS (RFC 8484, port
//! 443 — plain DNS on port 53 is blocked on many networks and proxies), so it works on every route, with or without
//! UDP, and the resolver sees the way out's address, as for a device behind it (`names`). Answers come back unchanged,
//! except for the lifetimes of kept ones. One larger than the asker takes over UDP (512 bytes for Chrome, which gives up
//! its own DNS client for the name otherwise) gets the TC bit, as from a router, and Chrome asks again over TCP (RFC 7766
//! framing), answered the same way.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;

use lb_platform::sockets::{next_client, next_datagram};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::task::JoinHandle;

use crate::dns_ports::bind_pair;
use crate::names::message::udp_room;
use crate::route::Route;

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

/// Opens the DNS endpoint of `route`.
pub async fn open(route: Arc<Route>) -> io::Result<DnsEndpoint> {
    let (udp, tcp, address) = bind_pair().await?;
    let tasks = vec![
        tokio::spawn(serve_udp(udp, route.clone())),
        tokio::spawn(serve_tcp(tcp, route)),
    ];
    Ok(DnsEndpoint { address, tasks })
}

async fn serve_udp(socket: Arc<UdpSocket>, route: Arc<Route>) {
    let mut buffer = vec![0u8; 4096];
    loop {
        // Chrome often closes a question's socket before the answer: it does not wait long for an HTTPS record.
        let (size, from) = next_datagram(&socket, &mut buffer).await;
        let query = buffer[..size].to_vec();
        let (socket, route) = (socket.clone(), route.clone());
        tokio::spawn(async move {
            if let Ok(answer) = route.names.ask(&route, &query).await {
                let _ = socket
                    .send_to(&fit_udp(answer, udp_room(&query)), from)
                    .await;
            }
        });
    }
}

async fn serve_tcp(listener: TcpListener, route: Arc<Route>) {
    loop {
        let (engine, _) = next_client(&listener).await;
        let route = route.clone();
        tokio::spawn(async move {
            let _ = pipe_tcp(engine, &route).await;
        });
    }
}

/// An answer for UDP: whole, or its header and question with the TC bit when it is larger than `room`.
fn fit_udp(mut answer: Vec<u8>, room: usize) -> Vec<u8> {
    if answer.len() <= room || answer.len() < 12 {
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
        let answer = route.names.ask(route, &query).await?;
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

    #[test]
    fn small_answers_stay_whole() {
        let answer = message(b"\x07example\x03com\x00\x00\x01\x00\x01", 16);
        assert_eq!(fit_udp(answer.clone(), 512), answer);
    }

    #[test]
    fn large_answers_keep_the_question_and_get_the_tc_bit() {
        let question = b"\x07example\x03com\x00\x00\x41\x00\x01";
        let fitted = fit_udp(message(question, 500), 512);
        assert_eq!(fitted.len(), 12 + question.len());
        assert_eq!(fitted[2] & 0x02, 0x02);
        assert_eq!(&fitted[6..12], &[0; 6]);
        assert_eq!(&fitted[12..], question);
    }
}
