//! The two sockets of a DNS endpoint on one `127.0.0.1` port. The port is a free TCP port the system picks, then its
//! UDP twin. TCP comes first because Windows keeps whole blocks of ports from TCP (Hyper-V, Docker, WinNAT
//! reservations) while handing them out for UDP: a UDP-first pair landed in such a block, and the next ports the system
//! picked lay in the same block, so every attempt failed with access denied (10013, the engine checks of
//! 2026-12-18). The UDP twin may still be taken by another socket, so a few ports are tried before a start fails.

use std::future::Future;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use tokio::net::{TcpListener, UdpSocket};

/// How many ports are tried for the pair.
const PORT_ATTEMPTS: usize = 16;

/// Runs `attempt` until it succeeds, at most `times` times; the last error when none does.
async fn retried<T, F, Fut>(times: usize, mut attempt: F) -> io::Result<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = io::Result<T>>,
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

/// A TCP listener and a UDP socket on the same free port, tried up to [`PORT_ATTEMPTS`] times.
pub(crate) async fn bind_pair() -> io::Result<(Arc<UdpSocket>, TcpListener, SocketAddr)> {
    retried(PORT_ATTEMPTS, || async {
        let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let address = tcp.local_addr()?;
        let udp = Arc::new(UdpSocket::bind(address).await?);
        Ok((udp, tcp, address))
    })
    .await
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[tokio::test]
    async fn a_port_whose_twin_is_taken_is_given_up_for_another() {
        let calls = AtomicUsize::new(0);
        let done = retried(5, || async {
            let call = calls.fetch_add(1, Ordering::SeqCst);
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
}
