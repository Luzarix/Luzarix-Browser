//! Errors of parsing and writing.

/// What is wrong with a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocksError {
    /// The buffer ends before the message: at least this many more bytes are needed.
    Incomplete(usize),
    /// The version byte is not the protocol's.
    Version(u8),
    /// An address type SOCKS5 does not define.
    AddressType(u8),
    /// A command the protocol does not define.
    Command(u8),
    /// A reserved byte is not zero.
    Reserved(u8),
    /// A domain name is empty or not valid UTF-8.
    Domain,
    /// A field is longer than the protocol allows (domain, user name, password: 255 bytes).
    TooLong(&'static str),
    /// A field must not be empty (method list, user name).
    Empty(&'static str),
}

impl std::fmt::Display for SocksError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Incomplete(more) => write!(f, "{more} more bytes needed"),
            Self::Version(version) => write!(f, "unexpected version {version}"),
            Self::AddressType(kind) => write!(f, "unknown address type {kind}"),
            Self::Command(command) => write!(f, "unknown command {command}"),
            Self::Reserved(value) => write!(f, "reserved byte is {value}, not 0"),
            Self::Domain => write!(f, "the domain name is empty or not UTF-8"),
            Self::TooLong(field) => write!(f, "{field} is longer than 255 bytes"),
            Self::Empty(field) => write!(f, "{field} is empty"),
        }
    }
}

impl std::error::Error for SocksError {}

/// Result of parsing or writing.
pub type SocksResult<T> = Result<T, SocksError>;

/// `Incomplete` unless `buffer` holds at least `needed` bytes.
pub(crate) fn need(buffer: &[u8], needed: usize) -> SocksResult<()> {
    if buffer.len() < needed {
        Err(SocksError::Incomplete(needed - buffer.len()))
    } else {
        Ok(())
    }
}

/// A length byte for a field of at most 255 bytes.
pub(crate) fn short_len(field: &'static str, bytes: &[u8]) -> SocksResult<u8> {
    u8::try_from(bytes.len()).map_err(|_| SocksError::TooLong(field))
}
