//! zstd of transfer files. Writing: the reference zstd at level 19 with long-distance matching (window 64 MiB) and
//! worker threads on Windows; the pure-Rust encoder (fast level) on other systems until stage E builds there. Reading:
//! the pure-Rust decoder everywhere (files come from someone else's hands), windows up to 128 MiB.

use std::io::{self, Read, Write};

use crate::error::{TransferError, TransferResult};

/// zstd level of transfer files.
pub const LEVEL: i32 = 19;

/// log2 of the long-distance window.
pub const WINDOW_LOG: u32 = 26;

/// Compresses `input` into `output`.
#[cfg(windows)]
pub fn compress(mut input: impl Read, output: impl Write) -> io::Result<()> {
    let mut encoder = zstd::stream::Encoder::new(output, LEVEL)?;
    encoder.long_distance_matching(true)?;
    encoder.window_log(WINDOW_LOG)?;
    encoder.include_checksum(true)?;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    encoder.multithread(u32::try_from(threads).unwrap_or(1))?;
    io::copy(&mut input, &mut encoder)?;
    encoder.finish()?;
    Ok(())
}

/// Compresses `input` into `output`.
#[cfg(not(windows))]
pub fn compress(input: impl Read, output: impl Write) -> io::Result<()> {
    ruzstd::encoding::compress(input, output, ruzstd::encoding::CompressionLevel::Fastest);
    Ok(())
}

/// The decompressing reader of `input`.
pub fn decompress<R: Read>(input: R) -> TransferResult<impl Read> {
    ruzstd::decoding::StreamingDecoder::new(input)
        .map_err(|e| TransferError::rejected(format!("the content is not zstd: {e}")))
}

/// Compresses a small buffer.
pub fn compress_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = compress(bytes, &mut out);
    out
}

/// Decompresses a small buffer of at most `limit` bytes.
pub fn decompress_bytes(bytes: &[u8], limit: u64) -> TransferResult<Vec<u8>> {
    let mut out = Vec::new();
    decompress(bytes)?
        .take(limit + 1)
        .read_to_end(&mut out)
        .map_err(|e| TransferError::rejected(format!("the content is broken: {e}")))?;
    if out.len() as u64 > limit {
        return Err(TransferError::rejected(
            "the content is larger than allowed",
        ));
    }
    Ok(out)
}
