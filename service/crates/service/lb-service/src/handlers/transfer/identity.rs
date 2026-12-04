//! `transfer.identity`.

use std::sync::Arc;

use lb_api::methods::transfer::identity::{RecipientCode, TransferIdentity, TransferIdentityInfo};
use lb_rpc::Empty;
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<TransferIdentity, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: Empty,
) -> ApiResult<TransferIdentityInfo> {
    let _ = (context, params);
    let key = crate::transfer::identity(service)?;
    Ok(TransferIdentityInfo {
        recipient_code: RecipientCode(key.recipient_code()),
        key_fingerprint: lb_transfer::identity::fingerprint(&key.public_key()),
    })
}
