//! `proxies.*`.

mod add;
mod check;
mod delete;
mod import;
mod list;
mod rotate;
mod update;

use std::sync::Arc;

use lb_api::events::proxy::ProxiesChanged;
use lb_api::methods::proxies::info::{ProxyInfo, ProxyUrl};
use lb_diag::Secret;
use lb_server::MethodTable;
use lb_store::proxies::ProxyRecord;

use crate::convert::proxy_info;
use crate::errors::{ApiResult, from_store, invalid};
use crate::proxy_url::{ProxyAddress, parse_url, scheme};
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    list::register(table, service);
    add::register(table, service);
    update::register(table, service);
    delete::register(table, service);
    check::register(table, service);
    rotate::register(table, service);
    import::register(table, service);
}

/// Tells every client that the list of proxies is another one now, after a call of `client`.
pub(crate) fn announce_change(service: &Service, client: &str) {
    service.events.publish(&ProxiesChanged {
        by: Some(client.to_string()),
    });
}

/// Stores a parsed address as a proxy with a new id (the password goes to the secrets).
pub(crate) fn add_address(
    service: &Service,
    address: ProxyAddress,
    name: Option<String>,
    tags: Vec<String>,
) -> ApiResult<ProxyInfo> {
    let record = ProxyRecord {
        id: uuid::Uuid::new_v4(),
        name,
        protocol: scheme(address.protocol).to_string(),
        host: address.host,
        port: address.port,
        username: address.username,
        tags,
        rotate_url: None,
        last_check: None,
    };
    let password = address.password.map(Secret::new);
    service
        .secrets
        .set_proxy_password(&record.id.to_string(), password.as_ref())
        .map_err(from_store)?;
    service.proxies.put(record.clone()).map_err(from_store)?;
    Ok(proxy_info(service, &record))
}

/// Parses and stores a proxy URL.
pub(crate) fn add_url(
    service: &Service,
    url: &ProxyUrl,
    name: Option<String>,
    tags: Vec<String>,
) -> ApiResult<ProxyInfo> {
    let address = parse_url(&url.0).ok_or_else(|| invalid("url", "not a proxy URL"))?;
    add_address(service, address, name, tags)
}
