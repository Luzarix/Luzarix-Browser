//! `folders.delete`: the profiles leave it first; the folder goes when they all have.

use std::sync::Arc;

use lb_api::methods::folders::delete::{FolderDeleteParams, FolderDeleted, FoldersDelete};
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, from_store};
use crate::folders::{allowed, announce, move_all};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<FoldersDelete, _, _>(move |context, params| {
        let service = service.clone();
        async move { super::beside(move || handle(&service, &context, &params)).await }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: &FolderDeleteParams,
) -> ApiResult<FolderDeleted> {
    let profiles = allowed(service, context, &params.folder, params.force)?;
    move_all(service, &profiles, None, &context.client)?;
    service
        .folders
        .remove(&params.folder.0)
        .map_err(from_store)?;
    announce(service, &context.client);
    Ok(FolderDeleted {
        profiles: profiles.len() as u64,
    })
}
