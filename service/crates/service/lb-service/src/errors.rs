//! Errors of the service as `lba/1` error objects.

use lb_api::{ErrorKind, ErrorObject};
use lb_store::StoreError;

/// Result of a handler.
pub type ApiResult<T> = Result<T, ErrorObject>;

/// An error of `kind`.
pub fn error(kind: ErrorKind, message: impl Into<String>) -> ErrorObject {
    ErrorObject::new(kind, message)
}

/// A store error as an API error.
pub fn from_store(problem: StoreError) -> ErrorObject {
    match problem {
        StoreError::NotFound(what) => error(ErrorKind::NotFound, format!("not found: {what}")),
        StoreError::Conflict(what) => error(ErrorKind::Conflict, what),
        StoreError::StaleRevision { expected, actual } => {
            error(ErrorKind::Conflict, "stale revision")
                .with_detail(format!("expected {expected}, stored {actual}"))
        }
        StoreError::Format(what) => error(ErrorKind::Incompatible, what),
        StoreError::Protection(what) => {
            error(ErrorKind::InternalError, "secrets unavailable").with_detail(what)
        }
        StoreError::Io(problem) => match problem.kind() {
            std::io::ErrorKind::StorageFull => error(ErrorKind::Resource, problem.to_string()),
            _ => error(ErrorKind::InternalError, problem.to_string()),
        },
    }
}

/// `invalid_params` naming the member.
pub fn invalid(member: &str, message: impl Into<String>) -> ErrorObject {
    error(ErrorKind::InvalidParams, message).with_detail(member.to_string())
}
