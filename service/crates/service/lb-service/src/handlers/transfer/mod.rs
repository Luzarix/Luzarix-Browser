//! `transfer.*`: this manager's recipient code and the contacts of profile transfer.

mod contacts_add;
mod contacts_list;
mod contacts_remove;
mod identity;

use std::sync::Arc;

use lb_server::MethodTable;

use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    identity::register(table, service);
    contacts_list::register(table, service);
    contacts_add::register(table, service);
    contacts_remove::register(table, service);
}
