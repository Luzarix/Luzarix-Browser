//! `engines.remove`: `conflict` while profiles run on the engine.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::methods::engines::remove::{EngineRemoveParams, EnginesRemove};
use lb_rpc::Empty;
use lb_server::MethodTable;

use super::from_update;
use crate::errors::{ApiResult, error};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<EnginesRemove, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

async fn handle(service: &Service, params: EngineRemoveParams) -> ApiResult<Empty> {
    let _one_at_a_time = service.updates.installing.lock().await;
    let running = service
        .runtime
        .engines_in_use()
        .into_iter()
        .filter(|v| *v == params.version)
        .count();
    if running > 0 {
        return Err(error(
            ErrorKind::Conflict,
            format!("{running} profiles run on engine {}", params.version.0),
        )
        .with_detail("stop them first"));
    }
    service
        .runtime
        .engines
        .remove(&params.version, params.channel)
        .map_err(from_update)?;
    Ok(Empty::default())
}
