//! `proxies.check`: a listed proxy (the result is kept as its `last_check`) or a URL.

use std::sync::Arc;

use lb_api::methods::proxies::check::{ProxiesCheck, ProxyCheckParams};
use lb_api::methods::proxies::info::ProxyCheck;
use lb_server::MethodTable;

use crate::errors::{ApiResult, invalid};
use crate::proxy_checks::{check_address, check_listed};
use crate::proxy_url::parse_url;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProxiesCheck, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

async fn handle(service: &Arc<Service>, params: ProxyCheckParams) -> ApiResult<ProxyCheck> {
    let asked = params.service.as_deref();
    match (params.proxy, params.url) {
        (Some(proxy), None) => check_listed(service, &proxy, asked).await,
        (None, Some(url)) => {
            let address = parse_url(&url.0).ok_or_else(|| invalid("url", "not a proxy URL"))?;
            check_address(service, &address, asked, None).await
        }
        _ => Err(invalid("proxy", "give exactly one of `proxy` and `url`")),
    }
}
