//! SOCKS4 and SOCKS4a: `VN=4 CD DSTPORT DSTIP USERID NUL [DOMAIN NUL]` and the reply `VN=0 CD DSTPORT DSTIP`.
//! A destination IP `0.0.0.x` with `x != 0` means a domain follows (4a). Strings are at most 255 bytes.

use std::net::Ipv4Addr;

use crate::error::{SocksError, SocksResult, need};

/// The version byte of SOCKS4 requests.
pub const VERSION: u8 = 4;

/// What the client asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command4 {
    /// A TCP connection (1).
    Connect,
    /// A listening socket (2).
    Bind,
}

/// A request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request4 {
    /// The command.
    pub command: Command4,
    /// Port.
    pub port: u16,
    /// The IP, or the domain of a 4a request.
    pub target: Target4,
    /// The user id (may be empty).
    pub user_id: Vec<u8>,
}

/// Where a SOCKS4 request goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target4 {
    /// An IPv4 address (SOCKS4).
    Ip(Ipv4Addr),
    /// A domain name (SOCKS4a).
    Domain(String),
}

fn until_nul(buffer: &[u8], from: usize, field: &'static str) -> SocksResult<(Vec<u8>, usize)> {
    let rest = buffer.get(from..).unwrap_or_default();
    match rest.iter().take(256).position(|&b| b == 0) {
        Some(end) => Ok((rest[..end].to_vec(), from + end + 1)),
        None if rest.len() > 255 => Err(SocksError::TooLong(field)),
        None => Err(SocksError::Incomplete(1)),
    }
}

impl Request4 {
    /// Reads a request.
    pub fn parse(buffer: &[u8]) -> SocksResult<(Request4, usize)> {
        need(buffer, 8)?;
        if buffer[0] != VERSION {
            return Err(SocksError::Version(buffer[0]));
        }
        let command = match buffer[1] {
            1 => Command4::Connect,
            2 => Command4::Bind,
            other => return Err(SocksError::Command(other)),
        };
        let port = u16::from_be_bytes([buffer[2], buffer[3]]);
        let ip = Ipv4Addr::new(buffer[4], buffer[5], buffer[6], buffer[7]);
        let (user_id, after_user) = until_nul(buffer, 8, "user id")?;
        let [a, b, c, d] = ip.octets();
        if a == 0 && b == 0 && c == 0 && d != 0 {
            let (domain, end) = until_nul(buffer, after_user, "domain")?;
            let domain = String::from_utf8(domain).map_err(|_| SocksError::Domain)?;
            if domain.is_empty() {
                return Err(SocksError::Domain);
            }
            return Ok((
                Request4 {
                    command,
                    port,
                    target: Target4::Domain(domain),
                    user_id,
                },
                end,
            ));
        }
        Ok((
            Request4 {
                command,
                port,
                target: Target4::Ip(ip),
                user_id,
            },
            after_user,
        ))
    }

    /// Writes a request.
    pub fn write(&self, out: &mut Vec<u8>) -> SocksResult<()> {
        if self.user_id.len() > 255 || self.user_id.contains(&0) {
            return Err(SocksError::TooLong("user id"));
        }
        let command = match self.command {
            Command4::Connect => 1,
            Command4::Bind => 2,
        };
        out.extend_from_slice(&[VERSION, command]);
        out.extend_from_slice(&self.port.to_be_bytes());
        match &self.target {
            Target4::Ip(ip) => out.extend_from_slice(&ip.octets()),
            Target4::Domain(_) => out.extend_from_slice(&[0, 0, 0, 1]),
        }
        out.extend_from_slice(&self.user_id);
        out.push(0);
        if let Target4::Domain(domain) = &self.target {
            if domain.is_empty() || domain.len() > 255 || domain.as_bytes().contains(&0) {
                return Err(SocksError::Domain);
            }
            out.extend_from_slice(domain.as_bytes());
            out.push(0);
        }
        Ok(())
    }
}

/// A reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reply4 {
    /// Granted (0x5A); anything else is a refusal (0x5B–0x5D).
    pub code: u8,
    /// Port.
    pub port: u16,
    /// IP.
    pub ip: Ipv4Addr,
}

impl Reply4 {
    /// The "granted" code.
    pub const GRANTED: u8 = 0x5A;

    /// Reads a reply.
    pub fn parse(buffer: &[u8]) -> SocksResult<(Reply4, usize)> {
        need(buffer, 8)?;
        if buffer[0] != 0 {
            return Err(SocksError::Version(buffer[0]));
        }
        let port = u16::from_be_bytes([buffer[2], buffer[3]]);
        let ip = Ipv4Addr::new(buffer[4], buffer[5], buffer[6], buffer[7]);
        Ok((
            Reply4 {
                code: buffer[1],
                port,
                ip,
            },
            8,
        ))
    }

    /// Writes a reply.
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&[0, self.code]);
        out.extend_from_slice(&self.port.to_be_bytes());
        out.extend_from_slice(&self.ip.octets());
    }
}
