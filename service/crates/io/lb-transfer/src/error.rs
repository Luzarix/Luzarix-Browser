//! Why a transfer failed.

/// What went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferProblem {
    /// The file failed a check: decryption, signature, schema, limits, paths, sizes or hashes.
    Rejected,
    /// The file is protected by a password and none (or a wrong one) was given.
    Password,
    /// The file is encrypted to other recipients.
    NotForThisManager,
    /// The request itself is wrong (a bad recipient code, nothing to export).
    Invalid,
    /// Reading or writing files failed.
    Io,
}

/// An error of a transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferError {
    /// What went wrong.
    pub problem: TransferProblem,
    /// For people (never a secret value).
    pub message: String,
}

impl TransferError {
    /// An error.
    pub fn new(problem: TransferProblem, message: impl Into<String>) -> TransferError {
        TransferError {
            problem,
            message: message.into(),
        }
    }

    /// A failed check.
    pub fn rejected(message: impl Into<String>) -> TransferError {
        TransferError::new(TransferProblem::Rejected, message)
    }

    /// A failed file operation.
    pub fn io(what: &str, error: &std::io::Error) -> TransferError {
        TransferError::new(TransferProblem::Io, format!("{what}: {error}"))
    }
}

impl std::fmt::Display for TransferError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TransferError {}

/// Result of a transfer step.
pub type TransferResult<T> = Result<T, TransferError>;
