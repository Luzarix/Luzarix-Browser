//! `automation.cdp.disable`.

use std::sync::Arc;

use lb_api::common::selectors::ProfileTarget;
use lb_api::methods::automation::cdp_disable::AutomationCdpDisable;
use lb_rpc::Empty;
use lb_server::MethodTable;

use crate::errors::{ApiResult, from_store};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<AutomationCdpDisable, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, &params) }
    });
}

fn handle(service: &Service, params: &ProfileTarget) -> ApiResult<Empty> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    service.cdp.close(&id);
    Ok(Empty {})
}
