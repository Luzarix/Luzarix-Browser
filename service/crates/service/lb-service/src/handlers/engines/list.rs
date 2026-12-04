//! `engines.list`.

use std::sync::Arc;

use lb_api::methods::engines::list::{EngineList, EnginesList};
use lb_server::MethodTable;

use crate::errors::ApiResult;
use crate::service::Service;
use crate::updates::engine_info;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<EnginesList, _, _>(move |_context, _params| {
        let service = service.clone();
        async move { handle(&service) }
    });
}

fn handle(service: &Service) -> ApiResult<EngineList> {
    let engines = service
        .runtime
        .engines
        .installs()
        .iter()
        .map(|install| engine_info(service, install))
        .collect();
    Ok(EngineList { engines })
}
