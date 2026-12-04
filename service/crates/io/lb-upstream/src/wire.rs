//! Reading one SOCKS message of exactly its length: nothing of what follows it (the tunnel's data) is consumed.

use lb_socks::{SocksError, SocksResult};
use tokio::io::{AsyncRead, AsyncReadExt};

use crate::error::{UpstreamError, UpstreamResult};

/// A parser of `lb-socks`.
pub type Parser<T> = fn(&[u8]) -> SocksResult<(T, usize)>;

/// Reads bytes until `parse` accepts them as one message.
pub async fn read_message<S, T>(stream: &mut S, parse: Parser<T>) -> UpstreamResult<T>
where
    S: AsyncRead + Unpin,
{
    let mut buffer = Vec::with_capacity(32);
    loop {
        match parse(&buffer) {
            Ok((message, _)) => return Ok(message),
            Err(SocksError::Incomplete(more)) => {
                let start = buffer.len();
                buffer.resize(start + more, 0);
                stream.read_exact(&mut buffer[start..]).await?;
            }
            Err(e) => return Err(UpstreamError::Protocol(e.to_string())),
        }
    }
}
