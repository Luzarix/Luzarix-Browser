//! One JSON message per line, UTF-8, at most 4 MiB.

use tokio::io::{AsyncBufRead, AsyncBufReadExt};

/// Largest message, newline excluded.
pub const MAX_MESSAGE: usize = 4 * 1024 * 1024;

/// Why a line could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// The line is longer than [`MAX_MESSAGE`]; the connection is closed.
    TooLong,
    /// The transport failed.
    Io(std::io::Error),
}

/// Reads the next line without its newline; `Ok(None)` at the end of the stream.
pub async fn read_line<R: AsyncBufRead + Unpin>(
    reader: &mut R,
) -> Result<Option<Vec<u8>>, FrameError> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf().await.map_err(FrameError::Io)?;
        if available.is_empty() {
            return Ok(if line.is_empty() { None } else { Some(line) });
        }
        let (chunk, done) = match available.iter().position(|&b| b == b'\n') {
            Some(at) => (&available[..at], at + 1),
            None => (available, available.len()),
        };
        if line.len() + chunk.len() > MAX_MESSAGE {
            return Err(FrameError::TooLong);
        }
        line.extend_from_slice(chunk);
        let found = done > chunk.len();
        reader.consume(done);
        if found {
            return Ok(Some(line));
        }
    }
}

/// A message as one line.
pub fn encode(message: &impl serde::Serialize) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(message).unwrap_or_else(|_| b"{}".to_vec());
    bytes.push(b'\n');
    bytes
}
