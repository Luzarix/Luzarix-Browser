//! Handlers of `lba/1`, one module per group, one file per method. A method without a handler here is answered
//! `method_not_found` and is not listed by `session.hello`.

mod automation;
pub(crate) mod engines;
mod extensions;
mod fingerprint;
mod folders;
mod page;
mod profiles;
mod proxies;
mod service;
mod stream;
mod tor;
mod transfer;

use std::sync::Arc;

use lb_server::MethodTable;

use crate::service::Service;

/// Registers every implemented handler.
pub fn register_all(table: &mut MethodTable, service: &Arc<Service>) {
    service::register(table, service);
    profiles::register(table, service);
    folders::register(table, service);
    proxies::register(table, service);
    tor::register(table, service);
    engines::register(table, service);
    fingerprint::register(table, service);
    transfer::register(table, service);
    stream::register(table, service);
    automation::register(table, service);
    extensions::register(table, service);
    page::register(table, service);
}
