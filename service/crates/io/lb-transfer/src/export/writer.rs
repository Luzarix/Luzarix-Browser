//! Pass two of an export: the [`Archive`] through zstd and age into `<to>.part`, renamed to `<to>` when complete.

use std::fs::File;
use std::io::{BufWriter, Write};

use sha2::{Digest, Sha256};

use super::ExportRequest;
use super::archive::Archive;
use super::collect::Planned;
use crate::error::{TransferError, TransferResult};
use crate::progress::Counting;

/// A writer that hashes and counts what passes.
struct Hashing<W: Write> {
    inner: W,
    hasher: Sha256,
    size: u64,
}

impl<W: Write> Write for Hashing<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let written = self.inner.write(bytes)?;
        self.hasher.update(&bytes[..written]);
        self.size += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

/// Writes the file; returns its size and SHA-256.
pub fn write(
    request: &ExportRequest,
    manifest: &[u8],
    entries: &[Planned],
    progress: impl FnMut(u64, u64),
) -> TransferResult<(u64, String)> {
    let archive =
        Archive::new(manifest, entries).map_err(|e| TransferError::io("the archive", &e))?;
    let mut part = request.to.as_os_str().to_owned();
    part.push(".part");
    let part = std::path::PathBuf::from(part);
    let output = File::create(&part).map_err(|e| TransferError::io("the transfer file", &e))?;
    let mut hashing = Hashing {
        inner: BufWriter::new(output),
        hasher: Sha256::new(),
        size: 0,
    };
    let result = seal(archive, &request.protect, &mut hashing, progress);
    // Down to the disk: the sender's profile is handed over as soon as the file is there.
    let flushed = result.and_then(|()| {
        hashing
            .flush()
            .and_then(|()| hashing.inner.get_ref().sync_all())
            .map_err(|e| TransferError::io("the transfer file", &e))
    });
    if let Err(error) = flushed {
        let _ = std::fs::remove_file(&part);
        return Err(error);
    }
    let sha256: String = hashing
        .hasher
        .clone()
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let size = hashing.size;
    drop(hashing);
    std::fs::rename(&part, &request.to).map_err(|e| TransferError::io("the transfer file", &e))?;
    Ok((size, sha256))
}

fn seal(
    archive: Archive<'_>,
    protect: &crate::crypto::encryption::Protect,
    output: &mut impl Write,
    progress: impl FnMut(u64, u64),
) -> TransferResult<()> {
    let mut encrypted = crate::crypto::encryption::encrypt(protect, output)?;
    let total = archive.size();
    let counting = Counting::new(archive, total, progress);
    crate::compress::compress(counting, total, &mut encrypted)
        .map_err(|e| TransferError::io("the archive", &e))?;
    encrypted
        .finish()
        .map_err(|e| TransferError::io("the transfer file", &e))?;
    Ok(())
}
