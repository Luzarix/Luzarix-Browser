//! `transfer.contacts.list`.

use std::sync::Arc;

use lb_api::methods::transfer::contacts_list::{ContactList, TransferContactsList};
use lb_rpc::Empty;
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<TransferContactsList, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: Empty,
) -> ApiResult<ContactList> {
    let _ = (context, params);
    Ok(ContactList {
        contacts: crate::transfer::contacts::all(service),
    })
}
