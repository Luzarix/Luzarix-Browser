//! Errors of the commands: the stable `kind` of `lba/1` (`docs/reference/api.md`, «Errors») that the interface branches on and
//! translates, the service's English text, and its detail (another client's name, a member path).

use lb_api::ErrorKind;
use lb_api_client::CallError;
use serde::Serialize;

/// Kind of an error raised before the service could answer: it is not running and could not be started.
pub const UNREACHABLE: &str = "unreachable";

/// An error as the interface receives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppError {
    /// An `lba/1` error kind (`force_required`, `validation_failed`, …) or [`UNREACHABLE`].
    pub kind: String,
    /// English text for the log and as a fallback.
    pub message: String,
    /// Machine-oriented detail of the service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Result of a command.
pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    /// The service is not reachable.
    pub fn unreachable(error: &std::io::Error) -> AppError {
        AppError {
            kind: UNREACHABLE.into(),
            message: error.to_string(),
            detail: None,
        }
    }
}

impl From<CallError> for AppError {
    fn from(error: CallError) -> AppError {
        match error {
            CallError::Api(object) => AppError {
                kind: kind_name(object.data.kind),
                message: object.message,
                detail: object.data.detail,
            },
            CallError::Io(error) => AppError::unreachable(&error),
        }
    }
}

/// The wire name of a kind (`force_required`).
fn kind_name(kind: ErrorKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_else(|| "internal_error".into())
}

#[cfg(test)]
mod tests {
    use lb_api::ErrorObject;

    use super::*;

    #[test]
    fn a_service_error_keeps_its_kind_and_detail() {
        let object = ErrorObject::new(ErrorKind::ForceRequired, "created by lbctl")
            .with_detail("lbctl/0.1.0");
        let error = AppError::from(CallError::Api(object));
        assert_eq!(error.kind, "force_required");
        assert_eq!(error.detail.as_deref(), Some("lbctl/0.1.0"));
    }

    #[test]
    fn a_closed_connection_reads_as_unreachable() {
        let closed = std::io::Error::new(std::io::ErrorKind::BrokenPipe, "closed");
        assert_eq!(AppError::from(CallError::Io(closed)).kind, UNREACHABLE);
    }
}
