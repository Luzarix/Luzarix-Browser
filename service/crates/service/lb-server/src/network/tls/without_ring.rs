//! No TLS on this system yet.

use std::io;

use tokio::net::TcpStream;

use super::TlsIdentity;
use crate::network::socket::Bytes;

fn missing() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "this build has no TLS: only a loopback address can be used",
    )
}

pub(super) fn generate() -> io::Result<TlsIdentity> {
    Err(missing())
}

/// Never made.
#[derive(Clone)]
pub(crate) enum Acceptor {}

impl Acceptor {
    pub(crate) fn new(_identity: &TlsIdentity) -> io::Result<Acceptor> {
        Err(missing())
    }

    pub(crate) async fn accept(&self, _socket: TcpStream) -> io::Result<Box<dyn Bytes>> {
        match *self {}
    }
}
