//! `proxies.add`.

use std::sync::Arc;

use lb_api::methods::proxies::add::ProxiesAdd;
use lb_api::methods::proxies::add::ProxyAddParams;
use lb_api::methods::proxies::info::ProxyInfo;
use lb_server::{CallContext, MethodTable};

use crate::errors::from_store;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProxiesAdd, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProxyAddParams,
) -> ApiResult<ProxyInfo> {
    let mut info = super::add_url(service, &params.url, params.name, params.tags)?;
    if params.rotate_url.is_some() {
        let mut records = service.proxies.all().map_err(from_store)?;
        if let Some(record) = records.iter_mut().find(|r| r.id == info.id.0) {
            record.rotate_url = params.rotate_url.clone();
            service.proxies.put(record.clone()).map_err(from_store)?;
        }
        info.rotate_url = params.rotate_url;
    }
    super::announce_change(service, &context.client);
    Ok(info)
}
