//! `proxies.delete`: `conflict` while profiles use the proxy, unless `detach`.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::events::profile::ProfileUpdated;
use lb_api::methods::proxies::delete::ProxiesDelete;
use lb_api::methods::proxies::delete::ProxyDeleteParams;
use lb_profile_schema::network::Route;
use lb_rpc::Empty;
use lb_server::{CallContext, MethodTable};

use crate::convert::{is_active, summary_of};
use crate::errors::{error, from_store};

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProxiesDelete, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(service: &Service, context: &CallContext, params: ProxyDeleteParams) -> ApiResult<Empty> {
    let users = service.profiles.using_proxy(&params.proxy);
    if !users.is_empty() && !params.detach {
        let names: Vec<String> = users.iter().map(|id| id.0.to_string()).collect();
        return Err(
            error(ErrorKind::Conflict, "profiles use this proxy").with_detail(names.join(","))
        );
    }
    for id in users {
        if is_active(service.registry.status(&id)) {
            return Err(error(
                ErrorKind::InvalidState,
                "a running profile uses this proxy",
            ));
        }
        let profile = service
            .profiles
            .update(&id, None, |p| p.network.route = Route::Direct)
            .map_err(from_store)?;
        service.events.publish(&ProfileUpdated {
            profile: summary_of(service, &profile),
            by: Some(context.client.clone()),
        });
    }
    service.proxies.remove(params.proxy.0).map_err(from_store)?;
    service
        .secrets
        .set_proxy_password(&params.proxy.0.to_string(), None)
        .map_err(from_store)?;
    super::announce_change(service, &context.client);
    Ok(Empty {})
}
