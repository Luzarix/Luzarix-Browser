//! Echo servers: every byte (TCP) or datagram (UDP) goes back to its sender.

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
