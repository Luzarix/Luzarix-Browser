//! `engines.install_state`.

use std::sync::Arc;

use lb_api::methods::engines::install_state::EnginesInstallState;
use lb_server::MethodTable;

use crate::service::Service;
use crate::updates::arrival::install_state;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<EnginesInstallState, _, _>(move |_context, _params| {
        let state = install_state(&service);
        async move { Ok(state) }
    });
}
