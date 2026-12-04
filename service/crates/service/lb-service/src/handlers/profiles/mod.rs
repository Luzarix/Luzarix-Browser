//! `profiles.*` (starting and stopping come with the engine hosts, transfer with `lb-transfer`).

mod clone;
mod create;
mod delete;
mod get;
mod kill;
mod list;
mod start;
mod stop;
mod update;

use std::sync::Arc;

use lb_server::MethodTable;

use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    list::register(table, service);
    get::register(table, service);
    create::register(table, service);
    update::register(table, service);
    delete::register(table, service);
    clone::register(table, service);
    start::register(table, service);
    stop::register(table, service);
    kill::register(table, service);
}
