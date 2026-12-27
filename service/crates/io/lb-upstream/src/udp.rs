//! UDP to targets: directly (one dual-stack socket), or through a SOCKS5 relay — each datagram wrapped in the
//! RFC 1928 header `RSV RSV FRAG DST.ADDR DST.PORT`. Sending and receiving take `&self`, so one task may send while
//! another receives; buffers are the caller's, so no datagram allocates.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::ops::Range;
use std::sync::Arc;

use lb_socks::socks5::UdpHeader;
use lb_socks::{Address, Destination};
use socket2::{Domain, Protocol, SockRef, Socket, Type};
use tokio::net::{TcpStream, UdpSocket};

use crate::error::{UpstreamError, UpstreamResult};
use crate::names::Resolve;

/// A UDP association.
#[derive(Debug)]
pub struct UdpAssociation {
    socket: UdpSocket,
    way: Way,
}

#[derive(Debug)]
enum Way {
    /// Straight to targets; `dual` when the socket also reaches IPv4 (as mapped addresses).
    Direct { names: Arc<dyn Resolve>, dual: bool },
    /// Through the relay the socket is connected to; the association lives while `control` is open.
    Relayed {
        control: TcpStream,
        relay: SocketAddr,
    },
}

impl UdpAssociation {
    /// A direct association.
    pub async fn direct(names: Arc<dyn Resolve>) -> UpstreamResult<UdpAssociation> {
        let (socket, dual) = match on_random_port(true) {
            Ok(socket) => (socket, true),
            Err(_) => (on_random_port(false)?, false),
        };
        Ok(UdpAssociation {
            socket,
            way: Way::Direct { names, dual },
        })
    }

    /// An association through the SOCKS5 relay at `relay`, kept by `control`.
    pub async fn relayed(control: TcpStream, relay: SocketAddr) -> UpstreamResult<UdpAssociation> {
        let local: SocketAddr = match relay {
            SocketAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
            SocketAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
        };
        let socket = UdpSocket::bind(local).await?;
        socket.connect(relay).await?;
        Ok(UdpAssociation {
            socket,
            way: Way::Relayed { control, relay },
        })
    }

    /// The relay's address (none when direct).
    pub fn relay(&self) -> Option<SocketAddr> {
        match &self.way {
            Way::Direct { .. } => None,
            Way::Relayed { relay, .. } => Some(*relay),
        }
    }

    /// Sends `payload` to `target`; `scratch` is reused for the relay's header.
    pub async fn send(
        &self,
        target: &Destination,
        payload: &[u8],
        scratch: &mut Vec<u8>,
    ) -> UpstreamResult<()> {
        match &self.way {
            Way::Direct { names, dual } => {
                let ip = direct_ip(names.as_ref(), &target.address, *dual).await?;
                let to = SocketAddr::new(socket_ip(ip, *dual), target.port);
                self.socket.send_to(payload, to).await?;
            }
            Way::Relayed { .. } => {
                scratch.clear();
                scratch.extend_from_slice(&[0, 0, 0]);
                target
                    .write(scratch)
                    .map_err(|e| UpstreamError::Refused(e.to_string()))?;
                scratch.extend_from_slice(payload);
                self.socket.send(scratch).await?;
            }
        }
        Ok(())
    }

    /// Receives one datagram into `buffer`: its source and where its payload lies. Relayed datagrams that are not
    /// whole (fragments) or not SOCKS5 datagrams are dropped, as most clients do. In direct mode a target that refused
    /// a datagram does not end the association, whose other targets may answer: Windows reports the refusal as a reset
    /// of the next receive, and Chrome's own sockets pass over it as well.
    pub async fn recv(&self, buffer: &mut [u8]) -> UpstreamResult<(Destination, Range<usize>)> {
        loop {
            match &self.way {
                Way::Direct { .. } => {
                    let (size, from) = match self.socket.recv_from(buffer).await {
                        Err(e) if e.kind() == io::ErrorKind::ConnectionReset => continue,
                        got => got?,
                    };
                    return Ok((source(from), 0..size));
                }
                Way::Relayed { .. } => {
                    let size = self.socket.recv(buffer).await?;
                    if let Ok((header, used)) = UdpHeader::parse(&buffer[..size])
                        && header.fragment == 0
                    {
                        return Ok((header.destination, used..size));
                    }
                }
            }
        }
    }

    /// Resolves when the proxy closes the association's control connection (the association has then ended);
    /// never for a direct association.
    pub async fn closed(&self) {
        let Way::Relayed { control, .. } = &self.way else {
            return std::future::pending().await;
        };
        let mut sink = [0u8; 64];
        loop {
            if control.readable().await.is_err() {
                return;
            }
            match control.try_read(&mut sink) {
                Ok(0) => return,
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(_) => return,
            }
        }
    }
}

/// A socket on a random port, as Chrome's own for QUIC; Windows refuses one now and then, and chooses itself then.
fn on_random_port(dual: bool) -> io::Result<UdpSocket> {
    bound(dual, true).or_else(|_| bound(dual, false))
}

/// A bound socket: `dual` is an IPv6 one that also reaches IPv4 (`IPV6_V6ONLY` off).
fn bound(dual: bool, random: bool) -> io::Result<UdpSocket> {
    let (domain, any): (Domain, IpAddr) = match dual {
        true => (Domain::IPV6, Ipv6Addr::UNSPECIFIED.into()),
        false => (Domain::IPV4, Ipv4Addr::UNSPECIFIED.into()),
    };
    let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
    if dual {
        socket.set_only_v6(false)?;
    }
    if random {
        lb_platform::sockets::take_random_port(SockRef::from(&socket))?;
    }
    socket.bind(&SocketAddr::new(any, 0).into())?;
    socket.set_nonblocking(true)?;
    UdpSocket::from_std(socket.into())
}

async fn direct_ip(names: &dyn Resolve, address: &Address, dual: bool) -> UpstreamResult<IpAddr> {
    match address {
        Address::V4(ip) => Ok(IpAddr::V4(*ip)),
        Address::V6(_) if !dual => Err(UpstreamError::Refused("no IPv6 here".into())),
        Address::V6(ip) => Ok(IpAddr::V6(*ip)),
        Address::Domain(name) => names
            .resolve(name)
            .await?
            .into_iter()
            .find(|ip| dual || ip.is_ipv4())
            .ok_or_else(|| UpstreamError::Resolve(format!("{name}: no usable address"))),
    }
}

/// The address the socket sends to: IPv4 as a mapped IPv6 address on a dual-stack socket.
fn socket_ip(ip: IpAddr, dual: bool) -> IpAddr {
    match ip {
        IpAddr::V4(v4) if dual => IpAddr::V6(v4.to_ipv6_mapped()),
        other => other,
    }
}

/// The source of a direct datagram, mapped IPv4 back to IPv4.
fn source(from: SocketAddr) -> Destination {
    let address = match from.ip() {
        IpAddr::V4(ip) => Address::V4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(v4) => Address::V4(v4),
            None => Address::V6(ip),
        },
    };
    Destination {
        address,
        port: from.port(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn associations_do_not_leave_from_one_port_after_another() {
        for dual in [true, false] {
            let open: Vec<UdpSocket> = (0..10)
                .map(|_| on_random_port(dual).expect("socket"))
                .collect();
            let ports = open
                .iter()
                .map(|socket| socket.local_addr().expect("address").port());
            let ports: Vec<u16> = ports.collect();
            let neighbours = ports.windows(2).filter(|two| two[0].abs_diff(two[1]) < 9);
            assert!(neighbours.count() < 3, "{ports:?}");
        }
    }
}
