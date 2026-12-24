//! `extensions.remove`.

use std::sync::Arc;

use lb_api::methods::extensions::remove::{ExtensionsRemove, RemoveParams};
use lb_rpc::Empty;
use lb_server::{CallContext, MethodTable};

use super::owned;
use crate::errors::ApiResult;
use crate::extensions::{Place, closed, open, place};
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ExtensionsRemove, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Service,
    context: &CallContext,
    params: RemoveParams,
) -> ApiResult<Empty> {
    let id = owned(service, context, &params.profile, params.force)?;
    match place(service, &id)? {
        Place::Closed(user_data) => {
            closed::remove(service, &id, user_data, &params.extension).await?;
        }
        Place::Open(link) => open::remove(service, &id, &link, &params.extension).await?,
    }
    Ok(Empty::default())
}
