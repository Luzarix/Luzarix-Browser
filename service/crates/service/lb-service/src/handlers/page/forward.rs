//! A page-level call passed on to the profile's engine (`docs/control.md`, "Page-level groups"): the params arrive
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
    let answer = link.call_raw(M::NAME, value).await?;
    serde_json::from_value(answer).map_err(|e| {
        error(
            ErrorKind::InternalError,
            format!("engine answer to {}: {e}", M::NAME),
        )
    })
}
