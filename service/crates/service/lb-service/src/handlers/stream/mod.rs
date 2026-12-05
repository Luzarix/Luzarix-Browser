//! `stream.*`: the service encodes a ring of the page itself (`lb-encoder`), so the engine needs no encoder.

mod start;
mod stop;

use std::sync::Arc;

use lb_server::MethodTable;

use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    start::register(table, service);
    stop::register(table, service);
}
