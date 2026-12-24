//! `service.remote_access.*`. The token methods never run for a network client: the server refuses them
//! (`lb_api::local_only`).

use std::sync::Arc;

use lb_api::methods::service::remote_access::{
    ServiceRemoteAccessReplaceToken, ServiceRemoteAccessStatus, ServiceRemoteAccessToken,
};
use lb_server::MethodTable;

use crate::remote_access;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let own = service.clone();
    table.register::<ServiceRemoteAccessStatus, _, _>(move |_context, _| {
        let service = own.clone();
        async move { Ok(remote_access::status(&service).await) }
    });
    let own = service.clone();
    table.register::<ServiceRemoteAccessToken, _, _>(move |_context, _| {
        let service = own.clone();
        async move { remote_access::token(&service).await }
    });
    let own = service.clone();
    table.register::<ServiceRemoteAccessReplaceToken, _, _>(move |_context, _| {
        let service = own.clone();
        async move { remote_access::replace_token(&service).await }
    });
}
