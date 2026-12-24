//! `extensions.update`.

use std::sync::Arc;

use lb_api::methods::extensions::list::ExtensionInfo;
use lb_api::methods::extensions::update::{ExtensionUpdateParams, ExtensionsUpdate};
use lb_server::{CallContext, MethodTable};

use super::owned;
use crate::errors::ApiResult;
use crate::extensions::{Place, closed, open, place};
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ExtensionsUpdate, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Service,
    context: &CallContext,
    params: ExtensionUpdateParams,
) -> ApiResult<ExtensionInfo> {
    let id = owned(service, context, &params.profile, params.force)?;
    let wishes = (params.enabled, params.pinned);
    let extension = &params.extension;
    match place(service, &id)? {
        Place::Closed(user_data) => {
            closed::update(service, &id, user_data, extension, wishes).await
        }
        Place::Open(link) => open::update(service, &id, &link, extension, wishes).await,
    }
}
