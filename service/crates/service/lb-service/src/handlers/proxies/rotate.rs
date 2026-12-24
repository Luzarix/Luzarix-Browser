//! `proxies.rotate`: calls the proxy's rotation link, then checks it again.

use std::sync::Arc;
use std::time::Duration;

use lb_api::ErrorKind;
use lb_api::methods::proxies::info::ProxyCheck;
use lb_api::methods::proxies::rotate::{ProxiesRotate, ProxyRotateParams};
use lb_server::MethodTable;

use crate::errors::{ApiResult, error, from_store};
use crate::proxy_checks::check_listed;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProxiesRotate, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

async fn handle(service: &Arc<Service>, params: ProxyRotateParams) -> ApiResult<ProxyCheck> {
    let record = service
        .proxies
        .all()
        .map_err(from_store)?
        .into_iter()
        .find(|r| r.id == params.proxy.0)
        .ok_or_else(|| error(ErrorKind::NotFound, "no such proxy"))?;
    let link = record
        .rotate_url
        .ok_or_else(|| error(ErrorKind::InvalidParams, "the proxy has no rotation link"))?;
    lb_proxy_check::rotate(&link, Duration::from_secs(30))
        .await
        .map_err(|problem| error(ErrorKind::ProxyFailed, problem))?;
    check_listed(service, &params.proxy, None).await
}
