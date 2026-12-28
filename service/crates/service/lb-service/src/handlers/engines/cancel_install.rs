//! `engines.cancel_install`.

use std::sync::Arc;

use lb_api::methods::engines::cancel_install::{EngineInstallCancelled, EnginesCancelInstall};
use lb_server::MethodTable;

use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<EnginesCancelInstall, _, _>(move |_context, _params| {
        let cancelled = service.updates.cancel_download();
        async move { Ok(EngineInstallCancelled { cancelled }) }
    });
}
