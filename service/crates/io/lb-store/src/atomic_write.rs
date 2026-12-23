//! Files that are never seen half-written: the new content goes to `<name>.tmp`, the current file is copied to
//! `<name>.prev`, then the temporary file replaces the target in one rename. A crash at any point leaves a complete
//! target (old or new) and the previous version; a file written for the first time is its own previous version. A
//! target that cannot be read all the same (a power cut on a disk that promised more than it wrote) gives way to the
//! previous version.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// Points of a write a test can stop at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteStage {
    /// The temporary file is complete and synced.
    TemporaryWritten,
    /// The previous version is saved.
    PreviousSaved,
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(suffix);
    path.with_file_name(name)
}

/// The previous version of `path` kept by [`write_atomic`].
pub fn previous_of(path: &Path) -> PathBuf {
    sibling(path, ".prev")
}

/// One atomic write at a time in this process: writers of the same file would otherwise share `<name>.tmp` and
/// `<name>.prev` (a profile's start and its state update, fifty profiles starting together) and fail with
/// "access denied" or "file not found" in the middle of each other's rename. The writes are small; waiting is cheap.
static WRITING: Mutex<()> = Mutex::new(());

/// Replaces `path` with `bytes` atomically, keeping the previous version.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomic_observed(path, bytes, |_| Ok(()))
}

/// [`write_atomic`] for what nothing else can give back (keys): the second copy follows at once, so a damaged file loses
/// not even its last change.
pub fn write_twice(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomic(path, bytes)?;
    let _writing = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    save_previous(path)
}

/// [`write_atomic`] that calls `observe` at each stage (an error stops the write there, as a crash would).
pub fn write_atomic_observed(
    path: &Path,
    bytes: &[u8],
    mut observe: impl FnMut(WriteStage) -> io::Result<()>,
) -> io::Result<()> {
    let _writing = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = sibling(path, ".tmp");
    {
        let mut file = File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    observe(WriteStage::TemporaryWritten)?;
    let first = !path.exists();
    if !first {
        save_previous(path)?;
    }
    observe(WriteStage::PreviousSaved)?;
    fs::rename(&temporary, path)?;
    if first {
        save_previous(path)?;
    }
    Ok(())
}

/// Copies `path` to `<name>.prev`, down to the disk: a power cut that empties the file must not empty its copy too.
fn save_previous(path: &Path) -> io::Result<()> {
    let previous = previous_of(path);
    fs::copy(path, &previous)?;
    File::options().write(true).open(&previous)?.sync_all()
}

/// Whether `bytes` are a JSON document, whatever it says: the usual `readable` of [`read_with_fallback`]. A document
/// of a newer format is one too and never gives way to an older version.
pub fn is_json(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde::de::IgnoredAny>(bytes).is_ok()
}

/// Reads `path`; when it is missing or not `readable` and the previous version is, that version, which then takes the
/// place of the damaged file (kept as `<name>.damaged`).
pub fn read_with_fallback(path: &Path, readable: impl Fn(&[u8]) -> bool) -> io::Result<Vec<u8>> {
    let current = fs::read(path);
    let missing = matches!(&current, Err(error) if error.kind() == io::ErrorKind::NotFound);
    let damaged = current.as_ref().is_ok_and(|bytes| !readable(bytes));
    if !missing && !damaged {
        return current;
    }
    match fs::read(previous_of(path)) {
        Ok(previous) if readable(&previous) => {
            if let Ok(bytes) = &current {
                put_back(path, bytes, &previous)?;
            }
            Ok(previous)
        }
        _ => current,
    }
}

/// Replaces the `damaged` content of `path` with its previous version, unless a writer has replaced it meanwhile.
fn put_back(path: &Path, damaged: &[u8], previous: &[u8]) -> io::Result<()> {
    let _writing = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    if fs::read(path)? != damaged {
        return Ok(());
    }
    fs::write(sibling(path, ".damaged"), damaged)?;
    let temporary = sibling(path, ".tmp");
    fs::write(&temporary, previous)?;
    fs::rename(&temporary, path)
}
