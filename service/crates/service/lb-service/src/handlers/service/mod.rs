//! `service.*`.

mod info;
mod remote_access;
mod settings_get;
mod settings_set;
mod shutdown;

use std::sync::Arc;

use lb_server::MethodTable;

use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    info::register(table, service);
    remote_access::register(table, service);
    settings_get::register(table, service);
    settings_set::register(table, service);
    shutdown::register(table, service);
}
