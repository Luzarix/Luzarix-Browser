//! The lock on a file that the Tor client (Arti) holds while it uses a folder.
//!
//! Takes the place of Arti's own crate `fslock-guard` 0.9.2, with the same functions. That one asks Windows for the
//! 128-bit number of the locked file, which only NTFS and ReFS have: on a disk with FAT32 or exFAT, a USB stick as a
//! rule, the client did not start (Windows error 87). This one compares the number every disk has. When Arti does so
//! too, this crate can go.

#![forbid(unsafe_code)]

use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

use same_file::Handle;

/// A file with its lock held, until this is dropped. The file may be deleted through this alone.
#[derive(Debug)]
pub struct LockFileGuard {
    locked: File,
}

impl LockFileGuard {
    /// The lock on the file `path`, which is made if it is not there; waits for whoever holds it.
    pub fn lock<P: AsRef<Path>>(path: P) -> io::Result<LockFileGuard> {
        let path = path.as_ref();
        loop {
            let file = opened(path)?;
            file.lock()?;
            if is_at(&file, path)? {
                return Ok(LockFileGuard { locked: file });
            }
        }
    }

    /// The same without waiting: `None` when somebody else holds the lock.
    pub fn try_lock<P: AsRef<Path>>(path: P) -> io::Result<Option<LockFileGuard>> {
        let path = path.as_ref();
        let file = opened(path)?;
        match file.try_lock() {
            Ok(()) => Ok(is_at(&file, path)?.then_some(LockFileGuard { locked: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    /// Deletes the locked file; `path` is the one it was locked with.
    pub fn delete_lock_file<P: AsRef<Path>>(self, path: P) -> io::Result<()> {
        let path = path.as_ref();
        if is_at(&self.locked, path)? {
            std::fs::remove_file(path)
        } else {
            Err(io::Error::other("another file is at the path of the lock"))
        }
    }
}

impl Drop for LockFileGuard {
    /// Lets go of the lock at once, also while a child process still has a copy of the file's handle.
    fn drop(&mut self) {
        let _ = self.locked.unlock();
    }
}

fn opened(path: &Path) -> io::Result<File> {
    let mut how = OpenOptions::new();
    how.read(true).write(true).create(true).truncate(false);
    how.open(path)
}

/// Whether `file` is still the one at `path`: whoever held the lock before may have deleted it.
fn is_at(file: &File, path: &Path) -> io::Result<bool> {
    Ok(Handle::from_file(file.try_clone()?)? == Handle::from_path(path)?)
}
