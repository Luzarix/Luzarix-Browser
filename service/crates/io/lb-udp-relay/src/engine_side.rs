//! The relay socket an engine association talks to: `127.0.0.1`, a random port, datagrams only from the engine.
//! The engine's source is the one it declared in UDP ASSOCIATE, or else the first loopback sender.

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::ops::Range;

use lb_socks::socks5::UdpHeader;
use lb_socks::{Address, Destination};
use tokio::net::UdpSocket;

/// The engine's side of an association.
#[derive(Debug)]
pub struct EngineSide {
    socket: UdpSocket,
    engine: Option<SocketAddr>,
    this_computer: bool,
    ipv6: bool,
    /// The first byte the engine sent to a peer.
    first: Option<u8>,
}

impl EngineSide {
    /// A relay socket for an engine that declared `declared` as its source (`0.0.0.0:0` when unknown).
    pub async fn bind(declared: &Destination) -> io::Result<EngineSide> {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let engine = match declared.address {
            Address::V4(ip) if !ip.is_unspecified() && declared.port != 0 => {
                Some(SocketAddr::new(IpAddr::V4(ip), declared.port))
            }
            Address::V6(ip) if !ip.is_unspecified() && declared.port != 0 => {
                Some(SocketAddr::new(IpAddr::V6(ip), declared.port))
            }
            _ => None,
        };
        Ok(EngineSide {
            socket,
            engine,
            this_computer: true,
            ipv6: true,
            first: None,
        })
    }

    /// Drops datagrams to this computer: a proxy would look for their target on its own computer.
    pub fn without_this_computer(self) -> EngineSide {
        EngineSide {
            this_computer: false,
            ..self
        }
    }

    /// Drops datagrams to IPv6 addresses, for a way out that has none.
    pub fn without_ipv6(self) -> EngineSide {
        EngineSide {
            ipv6: false,
            ..self
        }
    }

    /// Whether datagrams to `address` go on.
    fn leads_to(&self, address: &Address) -> bool {
        (self.this_computer || !address.is_this_computer())
            && (self.ipv6 || !matches!(address, Address::V6(_)))
    }

    /// The relay socket's address (the reply's `BND.ADDR`).
    pub fn address(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Whether the engine's socket carries a QUIC connection: that begins with a long header, whose first bit is set;
    /// WebRTC begins with a STUN request, whose first two are not (RFC 9443).
    pub fn carries_quic(&self) -> bool {
        self.first.is_some_and(|byte| byte & 0x80 != 0)
    }

    /// The next datagram of the engine: its target and where its payload lies in `buffer`. Datagrams from other
    /// senders, fragments and malformed headers are dropped, and those to where this way does not lead.
    pub async fn recv(&mut self, buffer: &mut [u8]) -> io::Result<(Destination, Range<usize>)> {
        loop {
            let (size, from) = self.socket.recv_from(buffer).await?;
            if !from.ip().is_loopback() || self.engine.is_some_and(|engine| engine != from) {
                continue;
            }
            if let Ok((header, used)) = UdpHeader::parse(&buffer[..size])
                && header.fragment == 0
            {
                self.engine = Some(from);
                if !self.leads_to(&header.destination.address) {
                    continue;
                }
                if self.first.is_none() {
                    self.first = buffer[used..size].first().copied();
                }
                return Ok((header.destination, used..size));
            }
        }
    }

    /// Sends `payload` from `source` to the engine (dropped while the engine's address is unknown).
    pub async fn send(
        &self,
        source: &Destination,
        payload: &[u8],
        scratch: &mut Vec<u8>,
    ) -> io::Result<()> {
        let Some(engine) = self.engine else {
            return Ok(());
        };
        scratch.clear();
        scratch.extend_from_slice(&[0, 0, 0]);
        source
            .write(scratch)
            .map_err(|e| io::Error::other(e.to_string()))?;
        scratch.extend_from_slice(payload);
        self.socket.send_to(scratch, engine).await?;
        Ok(())
    }
}
