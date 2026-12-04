//! `transfer.contacts.add`.

use std::sync::Arc;

use lb_api::methods::transfer::contact::Contact;
use lb_api::methods::transfer::contacts_add::{ContactAddParams, TransferContactsAdd};
use lb_profile_schema::Timestamp;
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, invalid};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<TransferContactsAdd, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ContactAddParams,
) -> ApiResult<Contact> {
    let _ = context;
    lb_transfer::identity::recipient_key(&params.recipient_code.0)
        .map_err(|e| invalid("recipient_code", e.message))?;
    let now = Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    );
    crate::transfer::contacts::add(service, params, now)
}
