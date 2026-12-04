//! `transfer.contacts.remove`.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::methods::transfer::contacts_remove::{ContactRemoveParams, TransferContactsRemove};
use lb_rpc::Empty;
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, error};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<TransferContactsRemove, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ContactRemoveParams,
) -> ApiResult<Empty> {
    let _ = context;
    if !crate::transfer::contacts::remove(service, &params.recipient_code.0)? {
        return Err(error(ErrorKind::NotFound, "no such contact"));
    }
    Ok(Empty::default())
}
