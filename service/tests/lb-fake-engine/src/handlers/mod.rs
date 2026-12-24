//! Handlers of the fake engine, by group.

pub(crate) mod cdp;
pub(crate) mod data;
pub(crate) mod databases;
pub(crate) mod element;
pub(crate) mod extensions;
pub(crate) mod input;
pub(crate) mod lifecycle;
pub(crate) mod other;
pub(crate) mod page_output;
mod page_requests;
pub(crate) mod pages;
pub(crate) mod tracer;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::dispatch::invalid;

/// Parses params into a type of the contract.
pub(crate) fn parse<T: DeserializeOwned>(params: Value) -> Result<T, lb_api::ErrorObject> {
    serde_json::from_value(params).map_err(invalid)
}

/// Serialises a result.
pub(crate) fn value<T: Serialize>(result: T) -> Value {
    serde_json::to_value(result).unwrap_or_default()
}
