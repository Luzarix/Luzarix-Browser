//! `fingerprint.*`: generated models, the validator, the catalogue.

mod catalog_list;
mod generate;
mod validate;

use std::sync::Arc;

use lb_server::MethodTable;

use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    generate::register(table, service);
    validate::register(table, service);
    catalog_list::register(table, service);
}
