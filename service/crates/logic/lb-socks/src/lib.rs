//! SOCKS messages without I/O: every `parse` reads one message from the start of a buffer and returns it with the
//! number of bytes it took, or [`SocksError::Incomplete`] when more bytes are needed; every `write` appends one
//! message to a buffer. Malformed input is an error, never a panic.
//!
//! - [`socks5`]: greeting and method selection, username / password (RFC 1929), request, reply, UDP datagram header;
//! - [`socks4`]: SOCKS4 and SOCKS4a request and reply;
//! - [`address`]: the address forms of SOCKS5.

#![forbid(unsafe_code)]

pub mod address;
pub mod error;
pub mod socks4;
pub mod socks5;

pub use address::{Address, Destination};
pub use error::{SocksError, SocksResult};
