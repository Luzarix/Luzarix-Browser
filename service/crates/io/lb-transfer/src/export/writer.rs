//! Pass two of an export: the tar (manifest first, then the entries in manifest order) in the scratch folder, then
//! zstd and age into `<to>.part`, renamed to `<to>` when complete.

use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

use super::ExportRequest;
use super::collect::{Planned, Source};
use crate::error::{TransferError, TransferResult};

/// Name of the manifest entry.
pub const MANIFEST_ENTRY: &str = "manifest.json";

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

/// A reader that reports progress.
struct Counting<R: Read, F: FnMut(u64, u64)> {
    inner: R,
    done: u64,
    total: u64,
    progress: F,
}

impl<R: Read, F: FnMut(u64, u64)> Read for Counting<R, F> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buffer)?;
        self.done += read as u64;
        (self.progress)(self.done, self.total);
        Ok(read)
    }
}

fn header(size: u64) -> tar::Header {
    let mut header = tar::Header::new_ustar();
    header.set_size(size);
    header.set_mode(0o644);
    header.set_mtime(0);
    header.set_entry_type(tar::EntryType::Regular);
    header
}

/// Appends one entry; a path longer than ustar allows goes into a pax `path` record.
pub fn append(
    builder: &mut tar::Builder<impl Write>,
    path: &str,
    size: u64,
    data: impl Read,
) -> std::io::Result<()> {
    let mut head = header(size);
    if head.set_path(path).is_err() {
        builder.append_pax_extensions([("path", path.as_bytes())])?;
        head.set_path("long-path")?;
    }
    head.set_cksum();
    builder.append(&head, data)
}

fn write_tar(target: &Path, manifest: &[u8], entries: &[Planned]) -> TransferResult<u64> {
    let file = File::create(target).map_err(|e| TransferError::io("the scratch archive", &e))?;
    let mut builder = tar::Builder::new(BufWriter::new(file));
    let failed = |e: std::io::Error| TransferError::io("the archive", &e);
    append(
        &mut builder,
        MANIFEST_ENTRY,
        manifest.len() as u64,
        manifest,
    )
    .map_err(failed)?;
    for planned in entries {
        let content = &planned.content;
        match &planned.source {
            Source::Bytes(bytes) => {
                append(&mut builder, &content.path, content.size, bytes.as_slice())
            }
            Source::File(path) => File::open(path)
                .and_then(|file| append(&mut builder, &content.path, content.size, file)),
        }
        .map_err(failed)?;
    }
    let mut out = builder.into_inner().map_err(failed)?;
    out.flush().map_err(failed)?;
    std::fs::metadata(target).map(|m| m.len()).map_err(failed)
}

/// Writes the file; returns its size and SHA-256.
pub fn write(
    request: &ExportRequest,
    manifest: &[u8],
    entries: &[Planned],
    progress: impl FnMut(u64, u64),
) -> TransferResult<(u64, String)> {
    let archive = request.scratch.join("archive.tar");
    let total = write_tar(&archive, manifest, entries)?;
    let mut part = request.to.as_os_str().to_owned();
    part.push(".part");
    let part = std::path::PathBuf::from(part);
    let output = File::create(&part).map_err(|e| TransferError::io("the transfer file", &e))?;
    let mut hashing = Hashing {
        inner: BufWriter::new(output),
        hasher: Sha256::new(),
        size: 0,
    };
    let result = seal(&archive, total, &request.protect, &mut hashing, progress);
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
    archive: &Path,
    total: u64,
    protect: &crate::crypto::encryption::Protect,
    output: &mut impl Write,
    progress: impl FnMut(u64, u64),
) -> TransferResult<()> {
    let mut encrypted = crate::crypto::encryption::encrypt(protect, output)?;
    let input = File::open(archive).map_err(|e| TransferError::io("the scratch archive", &e))?;
    let counting = Counting {
        inner: input,
        done: 0,
        total,
        progress,
    };
    crate::compress::compress(counting, total, &mut encrypted)
        .map_err(|e| TransferError::io("compression", &e))?;
    encrypted
        .finish()
        .map_err(|e| TransferError::io("the transfer file", &e))?;
    Ok(())
}
