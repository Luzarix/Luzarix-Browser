//! `folders.create`.

use std::sync::Arc;

use lb_api::methods::folders::create::{FolderCreateParams, FoldersCreate};
use lb_api::methods::folders::info::FolderInfo;
use lb_server::{CallContext, MethodTable};
use lb_store::folders::FolderRecord;

use crate::errors::{ApiResult, from_store};
use crate::folders::{announce, info_of};
use crate::names;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<FoldersCreate, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: FolderCreateParams,
) -> ApiResult<FolderInfo> {
    let record = FolderRecord {
        name: names::of_folder("name", &params.name)?.0,
        color: params.color,
    };
    service.folders.create(record.clone()).map_err(from_store)?;
    announce(service, &context.client);
    Ok(info_of(service, record))
}
