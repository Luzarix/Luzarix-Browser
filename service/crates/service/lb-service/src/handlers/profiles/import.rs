//! `profiles.import`: checks a transfer file, unpacks it into a staging folder inside `profiles/` and moves each
//! profile in by a rename; on any error nothing remains.

use std::path::Path;
use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::methods::profiles::import::{ImportParams, ImportResult, ProfilesImport};
use lb_diag::Secret;
use lb_server::{CallContext, MethodTable};
use lb_transfer::import::unpack;

use crate::errors::{ApiResult, error};
use crate::service::Service;
use crate::transfer::adopt::adopt;
use crate::transfer::{from_transfer, identity, scratch};

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesImport, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ImportParams,
) -> ApiResult<ImportResult> {
    let key = identity(service)?;
    let password = params.password.map(Secret::new);
    let staging = scratch(service, "import");
    let (path, folder) = (params.path.0.clone(), staging.clone());
    let unpacked = tokio::task::spawn_blocking(move || {
        unpack(Path::new(&path), &key, password.as_ref(), &folder)
    })
    .await
    .map_err(|e| error(ErrorKind::InternalError, e.to_string()));
    let result = match unpacked {
        Ok(Ok((_, staged))) => {
            let mut profiles = Vec::new();
            for profile in staged {
                if let Some(summary) = adopt(service, profile, params.on_conflict, &context.client)?
                {
                    profiles.push(summary);
                }
            }
            Ok(ImportResult {
                profiles,
                engine_installed: None,
            })
        }
        Ok(Err(problem)) => Err(from_transfer(problem)),
        Err(problem) => Err(problem),
    };
    let _ = std::fs::remove_dir_all(&staging);
    result
}
