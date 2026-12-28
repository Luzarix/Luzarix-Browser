//! `folders.*`: the folders the profiles are kept in.

mod create;
mod delete;
mod list;
mod rename;
mod set_color;

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_server::MethodTable;

use crate::errors::{ApiResult, error};
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    list::register(table, service);
    create::register(table, service);
    rename::register(table, service);
    set_color::register(table, service);
    delete::register(table, service);
}

/// Runs a change of many profile files beside the calls of the other clients.
async fn beside<T: Send + 'static>(
    work: impl FnOnce() -> ApiResult<T> + Send + 'static,
) -> ApiResult<T> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|problem| error(ErrorKind::InternalError, problem.to_string()))?
}
