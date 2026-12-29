//! `engines.install`: a release from the channel (checked against its signed manifest) or a local development build.

use std::path::Path;
use std::sync::Arc;

use lb_api::methods::engines::info::EngineInfo;
use lb_api::methods::engines::install::{EngineInstallParams, EnginesInstall};
use lb_server::MethodTable;

use super::from_install;
use crate::errors::{ApiResult, invalid};
use crate::service::Service;
use crate::updates::{Wanted, install_dev, install_release};

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<EnginesInstall, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

async fn handle(service: &Arc<Service>, params: EngineInstallParams) -> ApiResult<EngineInfo> {
    match (params.version, params.dev_path) {
        (Some(_), Some(_)) => Err(invalid("dev_path", "give either version or dev_path")),
        (None, Some(path)) => install_dev(service, Path::new(&path.0)).map_err(from_install),
        (version, None) => {
            let latest = Wanted::Latest { used: None };
            let wanted = version.as_ref().map_or(latest, Wanted::Version);
            let installed = install_release(service, wanted).await;
            installed.map_err(from_install)
        }
    }
}
