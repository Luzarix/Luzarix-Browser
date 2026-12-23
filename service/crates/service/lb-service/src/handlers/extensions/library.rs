//! `extensions.library.list` and `extensions.library.remove`.

use std::sync::Arc;

use lb_api::methods::extensions::library::{
    ExtensionsLibraryList, ExtensionsLibraryRemove, PackageInfo, PackageList, PackageTarget,
};
use lb_extensions::Package;
use lb_rpc::Empty;
use lb_server::MethodTable;

use crate::errors::ApiResult;
use crate::extensions::{blocking, library};
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let lister = service.clone();
    table.register::<ExtensionsLibraryList, _, _>(move |_context, _params| {
        let service = lister.clone();
        async move { list(&service).await }
    });
    let remover = service.clone();
    table.register::<ExtensionsLibraryRemove, _, _>(move |_context, params| {
        let service = remover.clone();
        async move { remove(&service, params).await }
    });
}

fn info(package: Package) -> PackageInfo {
    PackageInfo {
        icon: package.icon(),
        package: package.id,
        name: package.name,
        version: package.version,
        size_bytes: package.size_bytes,
    }
}

async fn list(service: &Service) -> ApiResult<PackageList> {
    let library = library(service);
    let packages = blocking(move || Ok(library.list().into_iter().map(info).collect())).await?;
    Ok(PackageList { packages })
}

async fn remove(service: &Service, params: PackageTarget) -> ApiResult<Empty> {
    let library = library(service);
    blocking(move || library.remove(&params.package)).await?;
    Ok(Empty::default())
}
