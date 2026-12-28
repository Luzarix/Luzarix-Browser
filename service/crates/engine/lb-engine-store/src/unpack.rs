//! Unpacking an engine zip: every entry must stay inside the target folder (no `..`, no absolute names); sizes and
//! counts are limited.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::error::{UpdateError, UpdateProblem};

/// Most entries in an engine archive.
pub const MAX_ENTRIES: usize = 50_000;

/// Most bytes an engine archive may unpack to.
pub const MAX_UNPACKED: u64 = 16 << 30;

fn refused(message: impl Into<String>) -> UpdateError {
    UpdateError::new(UpdateProblem::Archive, message)
}

/// How far an archive is unpacked, for somebody who looks from another thread.
#[derive(Debug, Default)]
pub struct Unpacked {
    written: AtomicU64,
    total: AtomicU64,
}

impl Unpacked {
    /// Bytes written, and bytes in all when the archive has told them.
    pub fn so_far(&self) -> (u64, Option<u64>) {
        let total = self.total.load(Ordering::Relaxed);
        let written = self.written.load(Ordering::Relaxed);
        (written, (total > 0).then_some(total))
    }
}

/// A file that counts what is written to it.
struct Counted<'a> {
    file: File,
    written: &'a AtomicU64,
}

impl Write for Counted<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = self.file.write(bytes)?;
        self.written.fetch_add(count as u64, Ordering::Relaxed);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

/// Unpacks `archive` into the empty folder `target`; returns the bytes written.
pub fn unpack(archive: &Path, target: &Path) -> Result<u64, UpdateError> {
    unpack_told(archive, target, &Unpacked::default())
}

/// [`unpack`] that tells how far it is.
pub fn unpack_told(archive: &Path, target: &Path, told: &Unpacked) -> Result<u64, UpdateError> {
    let file = File::open(archive).map_err(|e| UpdateError::io("the archive", &e))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| refused(format!("the archive is broken: {e}")))?;
    if zip.len() > MAX_ENTRIES {
        return Err(refused("the archive has too many entries"));
    }
    let size = zip.decompressed_size().unwrap_or(0);
    let size = u64::try_from(size).unwrap_or(0);
    told.total.store(size, Ordering::Relaxed);
    let mut total = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip
            .by_index(index)
            .map_err(|e| refused(format!("the archive is broken: {e}")))?;
        let name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
        let path = target.join(inside(&name, entry.enclosed_name())?);
        if entry.is_dir() {
            std::fs::create_dir_all(&path).map_err(|e| UpdateError::io("the engine folder", &e))?;
            continue;
        }
        total += entry.size();
        if total > MAX_UNPACKED {
            return Err(refused("the archive unpacks to more than 16 GiB"));
        }
        write_entry(&mut entry, &name, &path, &told.written)?;
    }
    Ok(total)
}

/// The relative path of an entry, or why it would leave the folder.
fn inside(name: &str, enclosed: Option<PathBuf>) -> Result<PathBuf, UpdateError> {
    let absolute = name.starts_with(['/', '\\']) || name.contains(':');
    enclosed
        .filter(|_| !absolute)
        .ok_or_else(|| refused(format!("the entry {name:?} leaves the engine folder")))
}

fn write_entry(
    entry: &mut zip::read::ZipFile<'_, File>,
    name: &str,
    path: &Path,
    written: &AtomicU64,
) -> Result<(), UpdateError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| UpdateError::io("the engine folder", &e))?;
    }
    let size = entry.size();
    let file = File::create(path).map_err(|e| UpdateError::io("an engine file", &e))?;
    let mut out = Counted { file, written };
    let written = io::copy(&mut entry.take(size + 1), &mut out)
        .map_err(|e| refused(format!("the entry {name:?} is broken: {e}")))?;
    if written != size {
        return Err(refused(format!(
            "the entry {name:?} is not the size it declares"
        )));
    }
    keep_mode(path, entry.unix_mode());
    Ok(())
}

#[cfg(unix)]
fn keep_mode(path: &Path, mode: Option<u32>) {
    use std::os::unix::fs::PermissionsExt;
    if let Some(mode) = mode {
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode & 0o755));
    }
}

#[cfg(not(unix))]
fn keep_mode(_path: &Path, _mode: Option<u32>) {}
