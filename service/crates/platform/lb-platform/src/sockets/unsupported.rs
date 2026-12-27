//! Hosts whose socket tables are not read yet (macOS: stage E).

use std::io;
use std::net::IpAddr;

use socket2::SockRef;
use tokio::net::TcpSocket;

use super::Socket;

pub(super) fn of_processes(_: &[u32]) -> io::Result<Vec<Socket>> {
    Err(io::ErrorKind::Unsupported.into())
}

pub(super) fn own_addresses() -> io::Result<Vec<IpAddr>> {
    Err(io::ErrorKind::Unsupported.into())
}

/// A refusal is final here as it is.
pub(super) fn take_first_refusal(_: &TcpSocket) -> io::Result<()> {
    Ok(())
}

/// Ports are random here as they are.
pub(super) fn take_random_port(_: SockRef<'_>) -> io::Result<()> {
    Ok(())
}

pub(super) fn is_refusal_of_port(_: &io::Error) -> bool {
    false
}
