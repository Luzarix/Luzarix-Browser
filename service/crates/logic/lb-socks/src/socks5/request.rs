//! The client's request: `VER CMD RSV ATYP DST.ADDR DST.PORT`.

use super::VERSION;
use crate::address::Destination;
use crate::error::{SocksError, SocksResult, need};

/// What the client asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// A TCP connection (1).
    Connect,
    /// A listening socket (2).
    Bind,
    /// A UDP association (3).
    UdpAssociate,
    /// Tor's extension (0xF0): the proxy resolves the destination's name and answers its address as the bound
    /// address. The engine resolves names this way, never on its own computer.
    Resolve,
}

impl Command {
    fn from_byte(byte: u8) -> SocksResult<Command> {
        match byte {
            1 => Ok(Command::Connect),
            2 => Ok(Command::Bind),
            3 => Ok(Command::UdpAssociate),
            0xF0 => Ok(Command::Resolve),
            other => Err(SocksError::Command(other)),
        }
    }

    fn byte(self) -> u8 {
        match self {
            Command::Connect => 1,
            Command::Bind => 2,
            Command::UdpAssociate => 3,
            Command::Resolve => 0xF0,
        }
    }
}

/// A request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The command.
    pub command: Command,
    /// The destination (for UDP ASSOCIATE: the client's expected source, often zero).
    pub destination: Destination,
}

impl Request {
    /// Reads a request.
    pub fn parse(buffer: &[u8]) -> SocksResult<(Request, usize)> {
        need(buffer, 3)?;
        if buffer[0] != VERSION {
            return Err(SocksError::Version(buffer[0]));
        }
        let command = Command::from_byte(buffer[1])?;
        if buffer[2] != 0 {
            return Err(SocksError::Reserved(buffer[2]));
        }
        let (destination, used) = Destination::parse(&buffer[3..])?;
        Ok((
            Request {
                command,
                destination,
            },
            3 + used,
        ))
    }

    /// Writes a request.
    pub fn write(&self, out: &mut Vec<u8>) -> SocksResult<()> {
        out.extend_from_slice(&[VERSION, self.command.byte(), 0]);
        self.destination.write(out)
    }
}
