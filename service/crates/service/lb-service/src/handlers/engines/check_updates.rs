//! `engines.check_updates`.

use std::sync::Arc;

use lb_api::methods::engines::check_updates::{EngineUpdates, EnginesCheckUpdates};
use lb_server::MethodTable;

use super::from_update;
use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<EnginesCheckUpdates, _, _>(move |_context, _params| {
        let service = service.clone();
        async move { handle(&service).await }
    });
}

async fn handle(service: &Service) -> ApiResult<EngineUpdates> {
    crate::updates::check(service).await.map_err(from_update)
}
