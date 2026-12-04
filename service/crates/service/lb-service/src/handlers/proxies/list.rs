//! `proxies.list`.

use std::sync::Arc;

use lb_api::common::paging::{Cursor, DEFAULT_LIMIT, MAX_LIMIT};
use lb_api::methods::proxies::list::ProxiesList;
use lb_api::methods::proxies::list::{ProxyList, ProxyListParams};
use lb_server::{CallContext, MethodTable};

use crate::convert::proxy_info;
use crate::errors::from_store;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProxiesList, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProxyListParams,
) -> ApiResult<ProxyList> {
    let _ = context;
    let mut all: Vec<_> = service
        .proxies
        .all()
        .map_err(from_store)?
        .into_iter()
        .filter(|r| params.tags.iter().all(|tag| r.tags.contains(tag)))
        .filter(|r| {
            params.search.as_ref().is_none_or(|text| {
                let text = text.to_lowercase();
                r.host.to_lowercase().contains(&text)
                    || r.name
                        .as_ref()
                        .is_some_and(|n| n.to_lowercase().contains(&text))
            })
        })
        .collect();
    all.sort_by_key(|r| r.id);
    let total = all.len() as u64;
    let start = params
        .after
        .as_ref()
        .and_then(|c| all.iter().position(|r| r.id.to_string() == c.0))
        .map_or(0, |i| i + 1);
    let limit = params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT) as usize;
    let page: Vec<_> = all.iter().skip(start).take(limit).collect();
    let next = (start + page.len() < all.len())
        .then(|| Cursor(page.last().map(|r| r.id.to_string()).unwrap_or_default()));
    Ok(ProxyList {
        proxies: page.iter().map(|r| proxy_info(service, r)).collect(),
        total,
        next,
    })
}
