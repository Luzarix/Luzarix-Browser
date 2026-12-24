//! Routes a method to its handler; methods the fake engine does not model are `not_supported`.

use lb_api::{ErrorKind, ErrorObject};
use serde_json::Value;

use crate::handlers;
use crate::state::Engine;

/// What a call produces: its result and the events to send before it.
#[derive(Debug)]
pub struct Outcome {
    /// Result or error.
    pub result: Result<Value, ErrorObject>,
    /// Events (`method`, `params`) to send first.
    pub events: Vec<(String, Value)>,
}

impl Outcome {
    /// A result without events.
    pub fn plain(result: Result<Value, ErrorObject>) -> Outcome {
        Outcome {
            result,
            events: Vec::new(),
        }
    }
}

/// Handles one call of the service.
pub fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    let group = method.split('.').next().unwrap_or_default();
    match group {
        "host" | "contexts" => handlers::lifecycle::call(engine, method, params),
        "pages" => handlers::pages::call(engine, method, params),
        "input" | "clipboard" => handlers::input::call(engine, method, params),
        "element" => handlers::element::call(engine, method, params),
        "extensions" => handlers::extensions::call(engine, method, params),
        "tracer" => handlers::tracer::call(engine, method, params),
        "cdp" => handlers::cdp::call(engine, method, params),
        "cookies" | "storage" | "permissions" | "downloads" | "dialogs" => {
            handlers::data::call(engine, method, params)
        }
        _ => handlers::other::call(engine, method, params),
    }
}

/// `not_supported` for a method the fake engine does not model.
pub fn unsupported(method: &str) -> Outcome {
    Outcome::plain(Err(ErrorObject::new(
        ErrorKind::NotSupported,
        format!("the fake engine has no {method}"),
    )))
}

/// `not_found` for an unknown profile or page.
pub fn not_found(what: &str) -> ErrorObject {
    ErrorObject::new(ErrorKind::NotFound, format!("no {what}"))
}

/// `invalid_params`.
pub fn invalid(problem: impl std::fmt::Display) -> ErrorObject {
    ErrorObject::new(ErrorKind::InvalidParams, "invalid params").with_detail(problem.to_string())
}
