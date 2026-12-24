//! `automation.*`: the DevTools endpoint of a running profile, kept by the service.

mod disable;
mod enable;

use std::sync::Arc;

use lb_server::MethodTable;

use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    enable::register(table, service);
    disable::register(table, service);
}
