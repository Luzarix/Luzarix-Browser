//! What a loop that serves many clients on one socket needs: one client that goes away ends nothing for the others.
//! Windows hands such a client over as an error of the listening socket itself.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::{TcpListener, TcpStream, UdpSocket};

/// The rest after an error that is no client's doing (no free handles), so that a loop does not run hot.
const REST: Duration = Duration::from_millis(50);

async fn pass_over(error: &io::Error) {
    let left = matches!(
        error.kind(),
        io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted
    );
    if !left {
        tokio::time::sleep(REST).await;
    }
}

/// The next client of `listener`; one that went away before its turn is passed over.
pub async fn next_client(listener: &TcpListener) -> (TcpStream, SocketAddr) {
    loop {
        match listener.accept().await {
            Ok(client) => return client,
            Err(error) => pass_over(&error).await,
        }
    }
}

/// The next datagram that comes to `socket`: how much of `buffer` it fills and its sender. An answer sent to a port that
/// is closed by then comes back as an error of the next receive on Windows (WSAECONNRESET), which is passed over.
pub async fn next_datagram(socket: &UdpSocket, buffer: &mut [u8]) -> (usize, SocketAddr) {
    loop {
        match socket.recv_from(buffer).await {
            Ok(datagram) => return datagram,
            Err(error) => pass_over(&error).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn an_answer_to_a_closed_port_does_not_end_the_socket() {
        let server = UdpSocket::bind("127.0.0.1:0").await.expect("bind");
        let at = server.local_addr().expect("address");
        let mut buffer = [0u8; 16];
        for _ in 0..3 {
            let gone = UdpSocket::bind("127.0.0.1:0").await.expect("bind");
            gone.send_to(b"question", at).await.expect("send");
            let (_, from) = next_datagram(&server, &mut buffer).await;
            drop(gone);
            let _ = server.send_to(b"answer", from).await;
        }
        let client = UdpSocket::bind("127.0.0.1:0").await.expect("bind");
        client.send_to(b"still there?", at).await.expect("send");
        let asked = tokio::time::timeout(Duration::from_secs(5), async {
            next_datagram(&server, &mut buffer).await
        });
        let (size, from) = asked.await.expect("the socket still receives");
        assert_eq!(from, client.local_addr().expect("address"));
        assert_eq!(&buffer[..size], b"still there?");
    }
}
