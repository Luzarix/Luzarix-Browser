//! Errors of the store.

use std::fmt;
use std::io;

/// Why a store operation failed.
#[derive(Debug)]
pub enum StoreError {
    /// No such profile or proxy.
    NotFound(String),
    /// A name is taken or an id exists already.
    Conflict(String),
    /// The stored revision is not the expected one.
    StaleRevision {
        /// Revision the caller expected.
        expected: u64,
        /// Revision on disk.
        actual: u64,
    },
    /// A stored file is not in a known format (written by a newer service, or damaged).
    Format(String),
    /// Protection of the secrets failed (another user, another computer, damaged file).
    Protection(String),
    /// A file system error.
    Io(io::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(what) => write!(f, "not found: {what}"),
            Self::Conflict(what) => write!(f, "conflict: {what}"),
            Self::StaleRevision { expected, actual } => {
                write!(f, "stale revision: expected {expected}, stored {actual}")
            }
            Self::Format(what) => write!(f, "unknown format: {what}"),
            Self::Protection(what) => write!(f, "secrets: {what}"),
            Self::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Result of a store operation.
pub type StoreResult<T> = Result<T, StoreError>;
