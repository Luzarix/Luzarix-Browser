//! The sockets processes hold (the operating system's own tables) and the addresses of this computer: the facts a leak
//! check compares a profile with; and the receiving side of a socket that serves many clients ([`next_client`],
//! [`next_datagram`]). Verified on macOS: no.

use std::io;
use std::net::{IpAddr, SocketAddr};

use socket2::SockRef;
use tokio::net::TcpSocket;

mod serving;
#[cfg(not(windows))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
use unsupported as sys;
#[cfg(windows)]
use windows as sys;

pub use serving::{next_client, next_datagram};

/// What a socket does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Socket {
    /// A TCP connection (open, opening or closing) to `remote`.
    Connection {
        /// The other end.
        remote: SocketAddr,
    },
    /// A UDP socket bound to `local`.
    Datagrams {
        /// Its own address.
        local: SocketAddr,
    },
}

/// The TCP connections and UDP sockets of the processes `pids`.
pub fn of_processes(pids: &[u32]) -> io::Result<Vec<Socket>> {
    sys::of_processes(pids)
}

/// The addresses of this computer's network interfaces, without loopback.
pub fn own_addresses() -> io::Result<Vec<IpAddr>> {
    let mut found = sys::own_addresses()?;
    found.retain(|address| !address.is_loopback() && !address.is_unspecified());
    Ok(found)
}

/// Lets `socket`, not connected yet, take the first refusal for the answer. Windows asks a port that refuses three more
/// times, which takes two seconds; other systems never do.
pub fn take_first_refusal(socket: &TcpSocket) -> io::Result<()> {
    sys::take_first_refusal(socket)
}

/// Lets the system choose the port of `socket`, not bound yet, at random, as Chrome does for its own. Windows gives one
/// after another otherwise, through all programs; other systems never do.
pub fn take_random_port(socket: SockRef<'_>) -> io::Result<()> {
    sys::take_random_port(socket)
}

/// Whether Windows refused a socket for the random port alone: another one gets a port of its usual order.
pub fn is_refusal_of_port(error: &io::Error) -> bool {
    sys::is_refusal_of_port(error)
}

#[cfg(all(test, windows))]
mod tests {
    use std::net::{TcpListener, TcpStream, UdpSocket};

    use super::*;

    #[test]
    fn the_sockets_of_this_process_are_found() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
        let at = listener.local_addr().expect("address");
        let _connection = TcpStream::connect(at).expect("connection");
        let datagrams = UdpSocket::bind("127.0.0.1:0").expect("datagrams");
        let six = UdpSocket::bind("[::1]:0").expect("IPv6 datagrams");
        let found = of_processes(&[std::process::id()]).expect("tables");
        assert!(found.contains(&Socket::Connection { remote: at }));
        for socket in [&datagrams, &six] {
            let local = socket.local_addr().expect("address");
            assert!(found.contains(&Socket::Datagrams { local }), "{local}");
        }
        assert!(of_processes(&[]).expect("tables").is_empty());
    }

    #[test]
    fn own_addresses_have_no_loopback() {
        let own = own_addresses().expect("addresses");
        assert!(own.iter().all(|address| !address.is_loopback()), "{own:?}");
    }
}
