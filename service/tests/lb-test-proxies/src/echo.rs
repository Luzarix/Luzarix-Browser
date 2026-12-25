//! Echo servers: every byte (TCP) or datagram (UDP) goes back to its sender; and a STUN server.

use std::net::Ipv4Addr;

use tokio::net::UdpSocket;

use crate::serve::listen;
use crate::{Seen, TestServer};

/// A TCP echo server; records each client.
pub async fn tcp_echo() -> TestServer {
    listen(|mut stream, seen| async move {
        if let Ok(peer) = stream.peer_addr() {
            seen.push(peer.to_string());
        }
        let (mut from, mut to) = stream.split();
        tokio::io::copy(&mut from, &mut to).await?;
        Ok(())
    })
    .await
}

/// A UDP echo server; records each sender.
pub async fn udp_echo() -> TestServer {
    let socket = UdpSocket::bind("127.0.0.1:0").await.expect("bind");
    let address = socket.local_addr().expect("address");
    let seen = Seen::default();
    let log = seen.clone();
    let task = tokio::spawn(async move {
        let mut buffer = vec![0u8; 65_536];
        while let Ok((size, from)) = socket.recv_from(&mut buffer).await {
            log.push(from.to_string());
            if socket.send_to(&buffer[..size], from).await.is_err() {
                return;
            }
        }
    });
    TestServer {
        address,
        seen,
        task,
    }
}

/// A STUN server that takes every client for `client`, after losing the first `lost` requests; records each request.
pub async fn stun(client: Ipv4Addr, lost: usize) -> TestServer {
    let socket = UdpSocket::bind("127.0.0.1:0").await.expect("bind");
    let address = socket.local_addr().expect("address");
    let seen = Seen::default();
    let log = seen.clone();
    let task = tokio::spawn(async move {
        let mut buffer = vec![0u8; 2048];
        while let Ok((size, from)) = socket.recv_from(&mut buffer).await {
            log.push(from.to_string());
            if size < 20 || log.all().len() <= lost {
                continue;
            }
            // Binding Response with the client's transaction id and one MAPPED-ADDRESS (port 40000).
            let mut answer = vec![0x01, 0x01, 0, 12];
            answer.extend_from_slice(&buffer[4..20]);
            answer.extend_from_slice(&[0, 1, 0, 8, 0, 1, 0x9C, 0x40]);
            answer.extend_from_slice(&client.octets());
            if socket.send_to(&answer, from).await.is_err() {
                return;
            }
        }
    });
    TestServer {
        address,
        seen,
        task,
    }
}
