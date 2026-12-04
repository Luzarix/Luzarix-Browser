//! `service.settings.get`.

use std::sync::Arc;

use lb_api::methods::service::settings::ServiceSettings;
use lb_api::methods::service::settings_get::ServiceSettingsGet;
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ServiceSettingsGet, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: lb_rpc::Empty,
) -> ApiResult<ServiceSettings> {
    let _ = (context, params);
    Ok(service.settings())
}
