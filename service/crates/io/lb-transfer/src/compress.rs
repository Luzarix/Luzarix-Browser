//! zstd of transfer files. Writing: the reference zstd with long-distance matching (window 64 MiB) on Windows, a strong
//! level for small archives and a fast one for the rest; the pure-Rust encoder (fast level) on other systems until
//! there are builds on macOS itself. Reading: the pure-Rust decoder everywhere (files come from someone else's hands), windows up
//! to 128 MiB.

use std::io::{self, Read, Write};

use crate::error::{TransferError, TransferResult};

/// The largest archive that is compressed at the strong level, in bytes.
pub const SMALL: u64 = 2 << 20;

/// zstd level of an archive of `size` bytes. Site data is mostly compressed already (pictures, scripts in the caches):
/// a stronger level saves a few per cent of a big archive and takes tens of times as long.
pub fn level(size: u64) -> i32 {
    if size <= SMALL { 19 } else { 3 }
}

/// log2 of the long-distance window.
pub const WINDOW_LOG: u32 = 26;

/// Worker threads: the fast level keeps up with a disk on two, and each one holds buffers of its own.
#[cfg(windows)]
const WORKERS: u32 = 2;

/// Compresses the `size` bytes of `input` into `output`.
#[cfg(windows)]
pub fn compress(mut input: impl Read, size: u64, output: impl Write) -> io::Result<()> {
    let mut encoder = zstd::stream::Encoder::new(output, level(size))?;
    // The size makes the window and the tables of a small archive small, here and at the reader.
    encoder.set_pledged_src_size(Some(size))?;
    encoder.long_distance_matching(true)?;
    encoder.window_log(WINDOW_LOG)?;
    encoder.include_checksum(true)?;
    if size > SMALL {
        encoder.multithread(WORKERS)?;
    }
    let mut buffer = vec![0; 1 << 17];
    loop {
        let read = input.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        encoder.write_all(&buffer[..read])?;
    }
    encoder.finish()?;
    Ok(())
}

/// Compresses the `size` bytes of `input` into `output`.
#[cfg(not(windows))]
pub fn compress(input: impl Read, _size: u64, output: impl Write) -> io::Result<()> {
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
    let _ = compress(bytes, bytes.len() as u64, &mut out);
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
