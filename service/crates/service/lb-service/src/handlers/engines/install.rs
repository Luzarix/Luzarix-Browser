//! `engines.install`: a release from the channel (checked against its signed manifest) or a local development build.

use std::path::Path;
use std::sync::Arc;

use lb_api::methods::engines::info::EngineInfo;
use lb_api::methods::engines::install::{EngineInstallParams, EnginesInstall};
use lb_server::MethodTable;

use super::from_update;
use crate::errors::{ApiResult, invalid};
use crate::service::Service;
use crate::updates::{install_dev, install_release};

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
        (None, Some(path)) => install_dev(service, Path::new(&path.0)).map_err(from_update),
        (version, None) => install_release(service, version.as_ref())
            .await
            .map_err(from_update),
    }
}
