//! `folders.rename`: the folder first, then its profiles. A profile that keeps the old name keeps the old folder with it.

use std::sync::Arc;

use lb_api::methods::folders::info::FolderInfo;
use lb_api::methods::folders::rename::{FolderRenameParams, FoldersRename};
use lb_profile_schema::profile::FolderName;
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, from_store};
use crate::folders::{allowed, announce, info_of, keep, move_all};
use crate::names;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<FoldersRename, _, _>(move |context, params| {
        let service = service.clone();
        async move { super::beside(move || handle(&service, &context, &params)).await }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: &FolderRenameParams,
) -> ApiResult<FolderInfo> {
    let name = names::of_folder("name", &params.name)?;
    let profiles = allowed(service, context, &params.folder, params.force)?;
    let record = service
        .folders
        .rename(&params.folder.0, &name.0)
        .map_err(from_store)?;
    let moved = move_all(service, &profiles, Some(&name), &context.client);
    if moved.is_err() {
        let left = FolderName(params.folder.0.trim().to_string());
        keep(service, Some(&left), &context.client);
    }
    announce(service, &context.client);
    moved.map(|()| info_of(service, record))
}
