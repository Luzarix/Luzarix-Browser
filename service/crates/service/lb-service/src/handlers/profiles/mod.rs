//! `profiles.*` (starting and stopping come with the engine hosts, transfer through `lb-transfer`).

mod change_exit;
mod check_leaks;
mod clone;
mod create;
mod delete;
mod export;
mod export_preview;
mod get;
mod import;
mod import_preview;
mod kill;
mod list;
mod locks;
mod reclaim;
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
    check_leaks::register(table, service);
    change_exit::register(table, service);
    export::register(table, service);
    export_preview::register(table, service);
    import_preview::register(table, service);
    import::register(table, service);
    reclaim::register(table, service);
}
