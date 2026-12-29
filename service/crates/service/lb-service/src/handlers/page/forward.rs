//! A page-level call passed on to the profile's engine (`docs/reference/control.md`, "Page-level groups"): the params arrive
//! checked against their type, the profile selector becomes the profile's id, and the engine's answer comes back as
//! the method's result.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_rpc::Method;
use lb_server::MethodTable;
use serde_json::Value;

use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;

/// Registers method `M` as passed on to the engine.
pub(crate) fn forward<M>(table: &mut MethodTable, service: &Arc<Service>)
where
    M: Method + 'static,
    M::Params: Send + Sync + 'static,
    M::Result: Send + 'static,
{
    let service = service.clone();
    table.register::<M, _, _>(move |_context, params| {
        let service = service.clone();
        async move { call::<M>(&service, &params).await }
    });
}

/// Calls method `M` of the engine of the profile `params` name.
pub(crate) async fn call<M: Method>(service: &Service, params: &M::Params) -> ApiResult<M::Result> {
    let mut value =
        serde_json::to_value(params).map_err(|e| error(ErrorKind::InternalError, e.to_string()))?;
    let selector = value["profile"].as_str().unwrap_or_default().to_string();
    let id = service.profiles.resolve(&selector).map_err(from_store)?;
    value["profile"] = Value::String(id.0.to_string());
    let link = service.runtime.link(&id)?;
    let mut answer = link.call_raw(M::NAME, value).await?;
    integral_numbers(&mut answer);
    serde_json::from_value(answer).map_err(|e| {
        error(
            ErrorKind::InternalError,
            format!("engine answer to {}: {e}", M::NAME),
        )
    })
}

/// Chromium's `base::Value` has no 64-bit integer, so an engine may write a counter as a double (`1.0`; 2026-12-19
/// `tracer.snapshot` failed on its revision). JSON numbers carry no such kind: integral ones become integers before
/// the answer meets its type (an `f64` field still takes them).
fn integral_numbers(value: &mut Value) {
    match value {
        Value::Number(number) if number.is_f64() => {
            let float = number.as_f64().unwrap_or(f64::NAN);
            if float.fract() == 0.0 && float.abs() < 9.0e15 {
                *value = if float >= 0.0 {
                    Value::from(float as u64)
                } else {
                    Value::from(float as i64)
                };
            }
        }
        Value::Array(items) => items.iter_mut().for_each(integral_numbers),
        Value::Object(map) => map.values_mut().for_each(integral_numbers),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn integral_doubles_become_integers() {
        let mut answer = json!({"revision": 3.0, "model": {"x": -2.0, "y": 1.5, "n": [7.0, 8]}});
        integral_numbers(&mut answer);
        assert_eq!(
            answer,
            json!({"revision": 3, "model": {"x": -2, "y": 1.5, "n": [7, 8]}})
        );
        assert!(answer["revision"].is_u64());
    }
}
