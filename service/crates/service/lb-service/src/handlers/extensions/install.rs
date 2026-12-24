//! `extensions.install`: the package goes into the library first, then into the profile.

use std::path::PathBuf;
use std::sync::Arc;

use lb_api::methods::extensions::install::{ExtensionsInstall, InstallParams};
use lb_api::methods::extensions::list::ExtensionInfo;
use lb_extensions::Package;
use lb_server::{CallContext, MethodTable};

use super::owned;
use crate::errors::{ApiResult, invalid};
use crate::extensions::{Place, blocking, closed, library, open, place};
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ExtensionsInstall, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Service,
    context: &CallContext,
    params: InstallParams,
) -> ApiResult<ExtensionInfo> {
    let id = owned(service, context, &params.profile, params.force)?;
    // A profile that starts or stops is refused before any work.
    place(service, &id)?;
    let package = package_of(service, &params).await?;
    let wishes = (params.enable, params.pin);
    match place(service, &id)? {
        Place::Closed(user_data) => closed::install(service, &id, user_data, package, wishes).await,
        Place::Open(link) => open::install(service, &id, &link, package, wishes).await,
    }
}

async fn package_of(service: &Service, params: &InstallParams) -> ApiResult<Package> {
    let library = library(service);
    match (params.path.clone(), params.package.clone()) {
        (Some(path), None) => {
            let path = PathBuf::from(path.0);
            if !path.is_absolute() {
                return Err(invalid("path", "the path must be absolute"));
            }
            // One at a time: the same file for many profiles is unpacked once and found after that.
            let _one = service.extension_work.lock().await;
            blocking(move || library.add(&path)).await
        }
        (None, Some(package)) => blocking(move || library.get(&package)).await,
        _ => Err(invalid("path", "give either path or package")),
    }
}
