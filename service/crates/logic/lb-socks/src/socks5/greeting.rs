//! The client's greeting (`VER NMETHODS METHODS`) and the server's method selection (`VER METHOD`).

use super::VERSION;
use crate::error::{SocksError, SocksResult, need};

/// An authentication method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    /// No authentication (0).
    NoAuth,
    /// GSS-API (1).
    Gssapi,
    /// Username / password (2).
    UserPass,
    /// No acceptable method (0xFF, server only).
    NoAcceptable,
    /// Any other value.
    Other(u8),
}

impl Method {
    /// From the wire.
    pub fn from_byte(byte: u8) -> Method {
        match byte {
            0 => Method::NoAuth,
            1 => Method::Gssapi,
            2 => Method::UserPass,
            0xFF => Method::NoAcceptable,
            other => Method::Other(other),
        }
    }

    /// To the wire.
    pub fn byte(self) -> u8 {
        match self {
            Method::NoAuth => 0,
            Method::Gssapi => 1,
            Method::UserPass => 2,
            Method::NoAcceptable => 0xFF,
            Method::Other(byte) => byte,
        }
    }
}

/// The client's greeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Greeting {
    /// Methods the client supports (1–255).
    pub methods: Vec<Method>,
}

impl Greeting {
    /// Reads a greeting.
    pub fn parse(buffer: &[u8]) -> SocksResult<(Greeting, usize)> {
        need(buffer, 2)?;
        if buffer[0] != VERSION {
            return Err(SocksError::Version(buffer[0]));
        }
        let count = usize::from(buffer[1]);
        if count == 0 {
            return Err(SocksError::Empty("method list"));
        }
        need(buffer, 2 + count)?;
        let methods = buffer[2..2 + count]
            .iter()
            .map(|b| Method::from_byte(*b))
            .collect();
        Ok((Greeting { methods }, 2 + count))
    }

    /// Writes a greeting.
    pub fn write(&self, out: &mut Vec<u8>) -> SocksResult<()> {
        if self.methods.is_empty() {
            return Err(SocksError::Empty("method list"));
        }
        let count =
            u8::try_from(self.methods.len()).map_err(|_| SocksError::TooLong("method list"))?;
        out.extend_from_slice(&[VERSION, count]);
        out.extend(self.methods.iter().map(|m| m.byte()));
        Ok(())
    }
}

/// The server's choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodSelection {
    /// The method chosen (or `NoAcceptable`).
    pub method: Method,
}

impl MethodSelection {
    /// Reads a method selection.
    pub fn parse(buffer: &[u8]) -> SocksResult<(MethodSelection, usize)> {
        need(buffer, 2)?;
        if buffer[0] != VERSION {
            return Err(SocksError::Version(buffer[0]));
        }
        Ok((
            MethodSelection {
                method: Method::from_byte(buffer[1]),
            },
            2,
        ))
    }

    /// Writes a method selection.
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&[VERSION, self.method.byte()]);
    }
}
