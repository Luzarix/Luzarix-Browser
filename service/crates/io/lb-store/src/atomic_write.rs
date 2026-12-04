//! Files that are never seen half-written: the new content goes to `<name>.tmp`, the current file is copied to
//! `<name>.prev`, then the temporary file replaces the target in one rename. A crash at any point leaves a complete
//! target (old or new) and, when there was one, the previous version.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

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

/// Replaces `path` with `bytes` atomically, keeping the previous version.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomic_observed(path, bytes, |_| Ok(()))
}

/// [`write_atomic`] that calls `observe` at each stage (an error stops the write there, as a crash would).
pub fn write_atomic_observed(
    path: &Path,
    bytes: &[u8],
    mut observe: impl FnMut(WriteStage) -> io::Result<()>,
) -> io::Result<()> {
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
    if path.exists() {
        fs::copy(path, previous_of(path))?;
    }
    observe(WriteStage::PreviousSaved)?;
    fs::rename(&temporary, path)
}

/// Reads `path`; when it is missing but a previous version exists (a crash before the first rename finished
/// replacing it on a file system without atomic replace), the previous version.
pub fn read_with_fallback(path: &Path) -> io::Result<Vec<u8>> {
    match fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && previous_of(path).exists() => {
            fs::read(previous_of(path))
        }
        other => other,
    }
}
