//! `extensions.list`.

use std::sync::Arc;

use lb_api::common::selectors::ProfileTarget;
use lb_api::methods::extensions::list::{ExtensionList, ExtensionsList};
use lb_server::MethodTable;

use crate::errors::{ApiResult, from_store};
use crate::extensions::{Place, closed, open, place};
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ExtensionsList, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

async fn handle(service: &Service, params: ProfileTarget) -> ApiResult<ExtensionList> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    let extensions = match place(service, &id)? {
        Place::Closed(user_data) => closed::list(service, &id, user_data).await?,
        Place::Open(link) => open::list(service, &id, &link).await?,
    };
    Ok(ExtensionList { extensions })
}
