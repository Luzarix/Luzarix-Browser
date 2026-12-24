//! `automation.cdp.enable`.

use std::sync::Arc;

use lb_api::common::selectors::ProfileTarget;
use lb_api::methods::automation::cdp_enable::{AutomationCdpEnable, CdpEndpoint};
use lb_server::MethodTable;

use crate::errors::{ApiResult, from_store};
use crate::runtime::cdp;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<AutomationCdpEnable, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

async fn handle(service: &Arc<Service>, params: ProfileTarget) -> ApiResult<CdpEndpoint> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    // Only a running profile has a browser to drive.
    service.runtime.link(&id)?;
    let ws_url = cdp::open(service, &id).await?;
    Ok(CdpEndpoint { ws_url })
}
