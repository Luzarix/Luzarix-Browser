//! Why a package was not taken.

use std::fmt;
use std::io;

/// Result of this crate.
pub type ExtensionResult<T> = Result<T, ExtensionError>;

/// Kind of a problem; its [`code`](ExtensionProblem::code) is stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionProblem {
    /// Neither a folder nor a file of a known kind.
    Kind,
    /// A CRX file whose signatures or header do not hold.
    Signature,
    /// A damaged archive.
    Archive,
    /// A name that leaves the package, a link, a program, two files of one name.
    Entry,
    /// Too many files or too many bytes.
    Limits,
    /// The manifest is missing or not one Chrome takes.
    Manifest,
    /// The package is not in the library, or the path does not exist.
    Missing,
    /// The disk.
    Io(io::ErrorKind),
}

impl ExtensionProblem {
    /// Stable name for clients.
    pub fn code(self) -> &'static str {
        match self {
            Self::Kind => "extension_kind",
            Self::Signature => "extension_signature",
            Self::Archive => "extension_archive",
            Self::Entry => "extension_entry",
            Self::Limits => "extension_limits",
            Self::Manifest => "extension_manifest",
            Self::Missing => "extension_missing",
            Self::Io(_) => "extension_io",
        }
    }
}

/// A problem with English text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionError {
    /// Kind.
    pub problem: ExtensionProblem,
    /// What exactly.
    pub message: String,
}

impl ExtensionError {
    /// A problem with its text.
    pub fn new(problem: ExtensionProblem, message: impl Into<String>) -> Self {
        Self {
            problem,
            message: message.into(),
        }
    }

    /// A disk error while working on `what`.
    pub fn io(what: &str, error: &io::Error) -> Self {
        Self::new(
            ExtensionProblem::Io(error.kind()),
            format!("{what}: {error}"),
        )
    }
}

impl fmt::Display for ExtensionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ExtensionError {}
