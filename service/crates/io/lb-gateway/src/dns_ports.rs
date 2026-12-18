//! The two sockets of a DNS endpoint on one `127.0.0.1` port. Windows keeps whole blocks of ports from TCP or from UDP
//! (Hyper-V, Docker, WinNAT reservations; `netsh int ipv4 show excludedportrange`), and the ports the system picks one
//! after another lie in the same block, so a pair taken only from system picks could fail every time with access
//! denied (10013, engine checks of 2026-12-18, twice). The attempts therefore alternate: a system-picked TCP port and
//! its UDP twin, a system-picked UDP port and its TCP twin, then ports chosen at random below the system's ephemeral
//! range, where reservations are rare.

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

/// Ports tried at random lie in `[LOW, LOW + SPAN)`: below the ephemeral range (49152 and up) and above the
/// well-known and most registered services.
const LOW: u16 = 20_000;
const SPAN: u16 = 25_000;

type Pair = (Arc<UdpSocket>, TcpListener, SocketAddr);

/// The `attempt`-th port to try: 0 lets the system pick (TCP first on even attempts, UDP first on odd ones) for the
/// first half of the attempts, a port of the random range after that.
fn port_for(attempt: usize, seed: u64) -> u16 {
    if attempt < PORT_ATTEMPTS / 2 {
        return 0;
    }
    // splitmix64 of the seed and the attempt: spread, not secret.
    let mut value = seed.wrapping_add((attempt as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    LOW + (value ^ (value >> 31)) as u16 % SPAN
}

async fn tcp_first(port: u16) -> io::Result<Pair> {
    let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let address = tcp.local_addr()?;
    let udp = Arc::new(UdpSocket::bind(address).await?);
    Ok((udp, tcp, address))
}

async fn udp_first(port: u16) -> io::Result<Pair> {
    let udp = Arc::new(UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).await?);
    let address = udp.local_addr()?;
    let tcp = TcpListener::bind(address).await?;
    Ok((udp, tcp, address))
}

/// A TCP listener and a UDP socket on the same free port, tried up to [`PORT_ATTEMPTS`] times.
pub(crate) async fn bind_pair() -> io::Result<Pair> {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as u64)
        ^ u64::from(std::process::id());
    let mut attempt = 0;
    retried(PORT_ATTEMPTS, || {
        let port = port_for(attempt, seed);
        let even = attempt % 2 == 0;
        attempt += 1;
        async move {
            if even {
                tcp_first(port).await
            } else {
                udp_first(port).await
            }
        }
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

    #[test]
    fn system_picks_come_first_then_ports_below_the_ephemeral_range() {
        assert_eq!(port_for(0, 7), 0);
        assert_eq!(port_for(PORT_ATTEMPTS / 2 - 1, 7), 0);
        let random: Vec<u16> = (PORT_ATTEMPTS / 2..PORT_ATTEMPTS)
            .map(|attempt| port_for(attempt, 7))
            .collect();
        assert!(
            random.iter().all(|port| (LOW..LOW + SPAN).contains(port)),
            "{random:?}"
        );
        assert!(random.windows(2).any(|pair| pair[0] != pair[1]));
    }

    #[tokio::test]
    async fn the_pair_shares_one_port() {
        let (_udp, tcp, address) = bind_pair().await.expect("a pair");
        assert_eq!(tcp.local_addr().expect("address"), address);
    }
}
