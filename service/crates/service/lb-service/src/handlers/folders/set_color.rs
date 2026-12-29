//! `folders.set_color`.

use std::sync::Arc;

use lb_api::methods::folders::info::FolderInfo;
use lb_api::methods::folders::set_color::{FolderColorParams, FoldersSetColor};
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, from_store};
use crate::folders::{announce, info_of};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<FoldersSetColor, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: FolderColorParams,
) -> ApiResult<FolderInfo> {
    let record = service
        .folders
        .set_color(&params.folder.0, params.color)
        .map_err(from_store)?;
    announce(service, &context.client);
    Ok(info_of(service, record))
}
