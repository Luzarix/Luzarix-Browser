//! Why a model cannot be generated.

/// A generation failure: the catalogue lacks data for the request, or a constraint cannot be met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateError(pub String);

impl std::fmt::Display for GenerateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GenerateError {}

/// Result of a step.
pub type GenerateResult<T> = Result<T, GenerateError>;

/// "The catalogue has no … for …".
pub fn missing(what: &str, for_what: &str) -> GenerateError {
    GenerateError(format!("the catalogue has no {what} for {for_what}"))
}
