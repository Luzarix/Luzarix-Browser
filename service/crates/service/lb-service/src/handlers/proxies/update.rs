//! `proxies.update`.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::methods::proxies::info::ProxyInfo;
use lb_api::methods::proxies::update::ProxiesUpdate;
use lb_api::methods::proxies::update::ProxyUpdateParams;
use lb_diag::Secret;
use lb_server::{CallContext, MethodTable};

use crate::convert::proxy_info;
use crate::errors::{error, from_store, invalid};
use crate::proxy_url::{parse_url, scheme};

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProxiesUpdate, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProxyUpdateParams,
) -> ApiResult<ProxyInfo> {
    let mut record = service
        .proxies
        .all()
        .map_err(from_store)?
        .into_iter()
        .find(|r| r.id == params.proxy.0)
        .ok_or_else(|| error(ErrorKind::NotFound, "no such proxy"))?;
    if let Some(url) = &params.url {
        let address = parse_url(&url.0).ok_or_else(|| invalid("url", "not a proxy URL"))?;
        record.protocol = scheme(address.protocol).to_string();
        record.host = address.host;
        record.port = address.port;
        record.username = address.username;
        let password = address.password.map(Secret::new);
        service
            .secrets
            .set_proxy_password(&record.id.to_string(), password.as_ref())
            .map_err(from_store)?;
    }
    if params.name.is_some() {
        record.name = params.name;
    }
    if let Some(tags) = params.tags {
        record.tags = tags;
    }
    if params.rotate_url.is_some() {
        record.rotate_url = params.rotate_url;
    }
    service.proxies.put(record.clone()).map_err(from_store)?;
    super::announce_change(service, &context.client);
    Ok(proxy_info(service, &record))
}
