//! SOCKS5 addresses: `ATYP` 1 (IPv4), 3 (domain, one length byte), 4 (IPv6), followed by the port.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use crate::error::{SocksError, SocksResult, need, short_len};

/// A host.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Address {
    /// IPv4.
    V4(Ipv4Addr),
    /// IPv6.
    V6(Ipv6Addr),
    /// A domain name (1–255 bytes of UTF-8).
    Domain(String),
}

impl Address {
    /// Whether this is the computer itself: loopback, the unspecified addresses (systems connect them to loopback),
    /// both also as IPv4-mapped addresses, and the names of [`is_localhost`]. An address written as a name counts as
    /// well.
    pub fn is_this_computer(&self) -> bool {
        match self {
            Address::V4(ip) => is_own(IpAddr::V4(*ip)),
            Address::V6(ip) => is_own(IpAddr::V6(*ip)),
            Address::Domain(name) => name.parse().map_or_else(|_| is_localhost(name), is_own),
        }
    }
}

/// Whether `name` always means the computer itself: `localhost` and every name under it (RFC 6761), as Chrome judges.
pub fn is_localhost(name: &str) -> bool {
    let name = name.strip_suffix('.').unwrap_or(name);
    let top = name.rsplit('.').next().unwrap_or(name);
    top.eq_ignore_ascii_case("localhost")
}

fn is_own(ip: IpAddr) -> bool {
    let ip = ip.to_canonical();
    ip.is_loopback() || ip.is_unspecified()
}

/// A host and a port.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Destination {
    /// Host.
    pub address: Address,
    /// Port.
    pub port: u16,
}

impl From<SocketAddr> for Destination {
    fn from(address: SocketAddr) -> Self {
        let host = match address.ip() {
            IpAddr::V4(ip) => Address::V4(ip),
            IpAddr::V6(ip) => Address::V6(ip),
        };
        Destination {
            address: host,
            port: address.port(),
        }
    }
}

impl Destination {
    /// Reads `ATYP ADDR PORT`.
    pub fn parse(buffer: &[u8]) -> SocksResult<(Destination, usize)> {
        need(buffer, 1)?;
        let (address, used) = match buffer[0] {
            1 => {
                need(buffer, 5)?;
                (
                    Address::V4(Ipv4Addr::new(buffer[1], buffer[2], buffer[3], buffer[4])),
                    5,
                )
            }
            4 => {
                need(buffer, 17)?;
                let mut octets = [0u8; 16];
                octets.copy_from_slice(&buffer[1..17]);
                (Address::V6(Ipv6Addr::from(octets)), 17)
            }
            3 => {
                need(buffer, 2)?;
                let len = usize::from(buffer[1]);
                need(buffer, 2 + len)?;
                let name =
                    std::str::from_utf8(&buffer[2..2 + len]).map_err(|_| SocksError::Domain)?;
                if name.is_empty() {
                    return Err(SocksError::Domain);
                }
                (Address::Domain(name.to_string()), 2 + len)
            }
            other => return Err(SocksError::AddressType(other)),
        };
        need(buffer, used + 2)?;
        let port = u16::from_be_bytes([buffer[used], buffer[used + 1]]);
        Ok((Destination { address, port }, used + 2))
    }

    /// Writes `ATYP ADDR PORT`.
    pub fn write(&self, out: &mut Vec<u8>) -> SocksResult<()> {
        match &self.address {
            Address::V4(ip) => {
                out.push(1);
                out.extend_from_slice(&ip.octets());
            }
            Address::V6(ip) => {
                out.push(4);
                out.extend_from_slice(&ip.octets());
            }
            Address::Domain(name) => {
                if name.is_empty() {
                    return Err(SocksError::Domain);
                }
                let len = short_len("domain", name.as_bytes())?;
                out.push(3);
                out.push(len);
                out.extend_from_slice(name.as_bytes());
            }
        }
        out.extend_from_slice(&self.port.to_be_bytes());
        Ok(())
    }
}
