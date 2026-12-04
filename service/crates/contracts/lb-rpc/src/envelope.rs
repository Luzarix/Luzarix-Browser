//! Messages of a connection: requests, responses and notifications (events).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::id::{Id, JsonRpcVersion, RequestId};

/// A method call. `params` is checked against the method's params schema (the protocol's methods table).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// `"2.0"`.
    pub jsonrpc: JsonRpcVersion,
    /// Chosen by the caller; echoed in the response.
    pub id: Id,
    /// Correlation id of the operation; a retry with the same id is answered once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<RequestId>,
    /// Wire name of the method (`profiles.start`).
    pub method: String,
    /// Params of the method; may be left out when the method takes none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

/// The answer to one request. `E` is the protocol's error object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "Response")]
pub struct Response<E> {
    /// `"2.0"`.
    pub jsonrpc: JsonRpcVersion,
    /// Id of the request; `null` only when the request could not be read.
    pub id: Option<Id>,
    /// Echo of the request's `request_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<RequestId>,
    /// `result` or `error`.
    #[serde(flatten)]
    pub outcome: Outcome<E>,
}

/// Either the `result` or the `error` member of a response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "Outcome")]
pub enum Outcome<E> {
    /// Result of the method; its schema is named by the protocol's methods table.
    Result(Value),
    /// The method failed.
    Error(E),
}

/// An event: no id, no answer. `params` is checked against the event's payload schema (the events table).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Notification {
    /// `"2.0"`.
    pub jsonrpc: JsonRpcVersion,
    /// Wire name of the event (`profile.state`).
    pub method: String,
    /// Payload of the event.
    pub params: Value,
}

/// Any message on a connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(rename = "Message")]
pub enum Message<E> {
    /// A method call.
    Request(Request),
    /// The answer to a call.
    Response(Response<E>),
    /// An event.
    Notification(Notification),
}

impl<E> Response<E> {
    /// A successful response to `request`.
    pub fn success(request: &Request, result: Value) -> Self {
        Self {
            jsonrpc: JsonRpcVersion::Spec20,
            id: Some(request.id.clone()),
            request_id: request.request_id.clone(),
            outcome: Outcome::Result(result),
        }
    }

    /// A failed response; `id` is `None` when the request could not be read.
    pub fn failure(id: Option<Id>, request_id: Option<RequestId>, error: E) -> Self {
        Self {
            jsonrpc: JsonRpcVersion::Spec20,
            id,
            request_id,
            outcome: Outcome::Error(error),
        }
    }
}
