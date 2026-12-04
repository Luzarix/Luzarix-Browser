//! Errors of `lba/1`: `{code, message, data: {kind, retryable, detail?}}`. Clients branch on `kind`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Stable name of an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// The message is not valid JSON.
    ParseError,
    /// Not a valid request, or the first request of the connection is not `session.hello`.
    InvalidRequest,
    /// The service has no such method (`session.hello` lists the methods it has).
    MethodNotFound,
    /// The params do not match the method's schema or break a rule outside it.
    InvalidParams,
    /// A fault of the service; its log has the details.
    InternalError,
    /// The profile's state does not allow it: not running, running, or handed over to another user.
    InvalidState,
    /// This service, engine or computer cannot do it (yet).
    NotSupported,
    /// Another operation holds the profile; retry later.
    Busy,
    /// No such profile, page, element, proxy, engine, download or contact.
    NotFound,
    /// No engine can run the profile, or the engine stopped answering.
    EngineUnavailable,
    /// The operation did not finish in time.
    Timeout,
    /// Not enough disk space, memory or handles.
    Resource,
    /// Versions do not match: API versions, or an engine older than the profile has already used.
    Incompatible,
    /// A name is taken, a revision is stale, or the object is in use (`detail` says by what).
    Conflict,
    /// The profile was created by another client (`detail` names it): repeat with `force`.
    ForceRequired,
    /// The proxy cannot be reached or refused the connection; the engine never falls back to a direct connection.
    ProxyFailed,
    /// The validator found errors in the profile: repeat with `confirm_errors` to start it anyway.
    ValidationFailed,
    /// A transfer file failed its checks: decryption, signature, hashes, limits or paths.
    TransferRejected,
    /// The page could not be loaded (`detail` carries the network error).
    NavigationFailed,
    /// The element is hidden, covered, disabled or detached.
    NotActionable,
    /// The connection is not allowed (remote access without a valid token).
    Unauthorized,
}

impl ErrorKind {
    /// JSON-RPC `code` of the kind.
    pub fn code(self) -> i32 {
        match self {
            Self::ParseError => -32700,
            Self::InvalidRequest => -32600,
            Self::MethodNotFound => -32601,
            Self::InvalidParams => -32602,
            Self::InternalError => -32603,
            Self::InvalidState => -32001,
            Self::NotSupported => -32002,
            Self::Busy => -32003,
            Self::NotFound => -32004,
            Self::EngineUnavailable => -32005,
            Self::Timeout => -32006,
            Self::Resource => -32007,
            Self::Incompatible => -32008,
            Self::Conflict => -32009,
            Self::ForceRequired => -32010,
            Self::ProxyFailed => -32011,
            Self::ValidationFailed => -32012,
            Self::TransferRejected => -32013,
            Self::NavigationFailed => -32014,
            Self::NotActionable => -32015,
            Self::Unauthorized => -32016,
        }
    }

    /// Whether the same request may succeed when sent again unchanged.
    pub fn retryable(self) -> bool {
        matches!(self, Self::Busy | Self::Timeout | Self::ProxyFailed)
    }
}

/// The `error` member of a failed response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ErrorObject {
    /// JSON-RPC code of `data.kind`.
    pub code: i32,
    /// Human-readable English text; may change between versions.
    pub message: String,
    /// Machine-readable details.
    pub data: ErrorData,
}

/// Details of an error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ErrorData {
    /// Stable name of the error.
    pub kind: ErrorKind,
    /// Whether the same request may succeed when sent again.
    pub retryable: bool,
    /// Machine-oriented detail: a member path, the other client's name, a network error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ErrorObject {
    /// An error of `kind` with an English `message`.
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            code: kind.code(),
            message: message.into(),
            data: ErrorData {
                kind,
                retryable: kind.retryable(),
                detail: None,
            },
        }
    }

    /// The same error with a detail.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.data.detail = Some(detail.into());
        self
    }
}
