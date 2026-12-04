//! Error objects of the server itself.

use lb_api::{ErrorKind, ErrorObject};

/// An error of `kind` with an English message.
pub fn error(kind: ErrorKind, message: impl Into<String>) -> ErrorObject {
    ErrorObject::new(kind, message)
}

/// `invalid_params` with the serde message as detail.
pub fn invalid_params(method: &str, detail: impl std::fmt::Display) -> ErrorObject {
    error(
        ErrorKind::InvalidParams,
        format!("invalid params of {method}"),
    )
    .with_detail(detail.to_string())
}

/// `method_not_found`.
pub fn method_not_found(method: &str) -> ErrorObject {
    error(ErrorKind::MethodNotFound, format!("no method {method}"))
}

/// `internal_error` (the details go to the log, not to the client).
pub fn internal(message: impl Into<String>) -> ErrorObject {
    error(ErrorKind::InternalError, message)
}
