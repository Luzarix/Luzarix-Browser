//! Why an engine could not be found, fetched or installed.

/// What went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateProblem {
    /// No release channel or no release key in this build.
    NoChannel,
    /// The channel or a download could not be reached.
    Network,
    /// A manifest's signature is missing, invalid or not made by a release key.
    Signature,
    /// A download's size or SHA-256 differs from its manifest.
    Hash,
    /// The archive is broken or breaks the limits (paths, sizes, counts).
    Archive,
    /// No release, asset or install matches.
    NotFound,
    /// Somebody ended the download.
    Cancelled,
    /// Reading or writing the engines folder failed.
    Io,
}

/// An error of the engine store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateError {
    /// What went wrong.
    pub problem: UpdateProblem,
    /// For people.
    pub message: String,
}

impl UpdateError {
    /// An error.
    pub fn new(problem: UpdateProblem, message: impl Into<String>) -> UpdateError {
        UpdateError {
            problem,
            message: message.into(),
        }
    }

    pub(crate) fn io(what: &str, error: &std::io::Error) -> UpdateError {
        UpdateError::new(UpdateProblem::Io, format!("{what}: {error}"))
    }

    /// The same error, its message prefixed with what it is about (`Widevine: …`).
    pub(crate) fn about(self, subject: &str) -> UpdateError {
        UpdateError::new(self.problem, format!("{subject}: {}", self.message))
    }
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for UpdateError {}
