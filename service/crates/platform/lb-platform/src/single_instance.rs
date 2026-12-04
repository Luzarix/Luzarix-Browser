//! One copy of a program per user: an exclusive lock on a file in the data folder, released when the guard drops or
//! the process ends (also when it crashes).

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

/// Holds the lock while it lives.
#[derive(Debug)]
pub struct InstanceGuard {
    _file: File,
}

/// Takes the lock at `path`; `Ok(None)` when another copy holds it.
pub fn acquire(path: &Path) -> io::Result<Option<InstanceGuard>> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(InstanceGuard { _file: file })),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(error)) => Err(error),
    }
}
