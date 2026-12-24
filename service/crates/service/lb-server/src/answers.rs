//! Responses as messages, and answers as they are remembered by request id.

use lb_api::{ErrorObject, Response};
use lb_rpc::Request;
use serde_json::{Value, json};

use crate::errors::internal;
use crate::framing::encode;

/// The response to `request`.
pub(crate) fn answer(request: &Request, outcome: Result<Value, ErrorObject>) -> Vec<u8> {
    let response = match outcome {
        Ok(result) => Response::success(request, result),
        Err(problem) => Response::failure(
            Some(request.id.clone()),
            request.request_id.clone(),
            problem,
        ),
    };
    encode(&response)
}

/// The response to a message that is no request.
pub(crate) fn failure(problem: ErrorObject) -> Vec<u8> {
    encode(&Response::failure(None, None, problem))
}

/// An outcome as it is remembered.
pub(crate) fn outcome_value(outcome: &Result<Value, ErrorObject>) -> Value {
    match outcome {
        Ok(result) => json!({ "result": result }),
        Err(problem) => json!({ "error": problem }),
    }
}

/// A remembered outcome.
pub(crate) fn outcome_from(stored: Value) -> Result<Value, ErrorObject> {
    match (stored.get("result"), stored.get("error")) {
        (Some(result), _) => Ok(result.clone()),
        (_, Some(problem)) => {
            Err(serde_json::from_value(problem.clone()).unwrap_or_else(|_| internal("cache")))
        }
        _ => Err(internal("cache")),
    }
}
