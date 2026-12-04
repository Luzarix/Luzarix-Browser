//! The server's reply: `VER REP RSV ATYP BND.ADDR BND.PORT`.

use super::VERSION;
use crate::address::Destination;
use crate::error::{SocksError, SocksResult, need};

/// The outcome of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyCode {
    /// Succeeded (0).
    Succeeded,
    /// General failure (1).
    GeneralFailure,
    /// Not allowed by the rule set (2).
    NotAllowed,
    /// Network unreachable (3).
    NetworkUnreachable,
    /// Host unreachable (4).
    HostUnreachable,
    /// Connection refused (5).
    ConnectionRefused,
    /// TTL expired (6).
    TtlExpired,
    /// Command not supported (7).
    CommandNotSupported,
    /// Address type not supported (8).
    AddressTypeNotSupported,
    /// Any other value.
    Other(u8),
}

impl ReplyCode {
    /// From the wire.
    pub fn from_byte(byte: u8) -> ReplyCode {
        match byte {
            0 => ReplyCode::Succeeded,
            1 => ReplyCode::GeneralFailure,
            2 => ReplyCode::NotAllowed,
            3 => ReplyCode::NetworkUnreachable,
            4 => ReplyCode::HostUnreachable,
            5 => ReplyCode::ConnectionRefused,
            6 => ReplyCode::TtlExpired,
            7 => ReplyCode::CommandNotSupported,
            8 => ReplyCode::AddressTypeNotSupported,
            other => ReplyCode::Other(other),
        }
    }

    /// To the wire.
    pub fn byte(self) -> u8 {
        match self {
            ReplyCode::Succeeded => 0,
            ReplyCode::GeneralFailure => 1,
            ReplyCode::NotAllowed => 2,
            ReplyCode::NetworkUnreachable => 3,
            ReplyCode::HostUnreachable => 4,
            ReplyCode::ConnectionRefused => 5,
            ReplyCode::TtlExpired => 6,
            ReplyCode::CommandNotSupported => 7,
            ReplyCode::AddressTypeNotSupported => 8,
            ReplyCode::Other(byte) => byte,
        }
    }
}

/// A reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// The outcome.
    pub code: ReplyCode,
    /// The bound address (for UDP ASSOCIATE: the relay to send datagrams to).
    pub bound: Destination,
}

impl Reply {
    /// Reads a reply.
    pub fn parse(buffer: &[u8]) -> SocksResult<(Reply, usize)> {
        need(buffer, 3)?;
        if buffer[0] != VERSION {
            return Err(SocksError::Version(buffer[0]));
        }
        if buffer[2] != 0 {
            return Err(SocksError::Reserved(buffer[2]));
        }
        let (bound, used) = Destination::parse(&buffer[3..])?;
        Ok((
            Reply {
                code: ReplyCode::from_byte(buffer[1]),
                bound,
            },
            3 + used,
        ))
    }

    /// Writes a reply.
    pub fn write(&self, out: &mut Vec<u8>) -> SocksResult<()> {
        out.extend_from_slice(&[VERSION, self.code.byte(), 0]);
        self.bound.write(out)
    }
}
