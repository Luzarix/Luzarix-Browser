//! `engines.list`.

use std::sync::Arc;

use lb_api::methods::engines::list::{EngineList, EnginesList};
use lb_server::MethodTable;

use crate::errors::ApiResult;
use crate::service::Service;
use crate::updates::engine_infos;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<EnginesList, _, _>(move |_context, _params| {
        let service = service.clone();
        async move { handle(&service) }
    });
}

fn handle(service: &Service) -> ApiResult<EngineList> {
    Ok(EngineList {
        engines: engine_infos(service),
    })
}
