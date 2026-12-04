//! `service.shutdown`.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::methods::service::shutdown::ServiceShutdown;
use lb_api::methods::service::shutdown::ShutdownParams;
use lb_rpc::Empty;
use lb_server::{CallContext, MethodTable};

use crate::errors::error;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ServiceShutdown, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(service: &Service, context: &CallContext, params: ShutdownParams) -> ApiResult<Empty> {
    let _ = context;
    if service.running_count() > 0 && !params.stop_profiles {
        return Err(
            error(ErrorKind::Busy, "profiles are running").with_detail("repeat with stop_profiles")
        );
    }
    service.request_shutdown();
    Ok(Empty {})
}
