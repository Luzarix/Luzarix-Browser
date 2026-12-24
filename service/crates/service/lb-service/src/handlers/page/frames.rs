//! `frames.open` and `frames.close`: passed on to the engine; the delivery belongs to the connection that opened it.

use std::sync::Arc;

use lb_api::methods::frames::close::{FramesClose, FramesCloseParams};
use lb_api::methods::frames::open::{FramesHandle, FramesOpen, FramesOpenParams};
use lb_rpc::Empty;
use lb_server::MethodTable;

use super::forward::call;
use super::held;
use crate::errors::{ApiResult, from_store};
use crate::runtime::holdings::Holding;
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let opening = service.clone();
    table.register::<FramesOpen, _, _>(move |context, params| {
        let service = opening.clone();
        async move { open(&service, context.connection, params).await }
    });
    let closing = service.clone();
    table.register::<FramesClose, _, _>(move |_context, params| {
        let service = closing.clone();
        async move { close(&service, params).await }
    });
}

fn profile_id(service: &Service, selector: &str) -> ApiResult<String> {
    let id = service.profiles.resolve(selector).map_err(from_store)?;
    Ok(id.0.to_string())
}

async fn open(
    service: &Service,
    connection: u64,
    params: FramesOpenParams,
) -> ApiResult<FramesHandle> {
    let profile = profile_id(service, &params.profile.0)?;
    let handle = call::<FramesOpen>(service, &params).await?;
    let frames = handle.frames.clone();
    service
        .holdings
        .add(connection, Holding::Frames { profile, frames });
    // The client may have gone while the engine was opening.
    if !service.events.connected(connection) {
        held::release(service, connection).await;
    }
    Ok(handle)
}

async fn close(service: &Service, params: FramesCloseParams) -> ApiResult<Empty> {
    let profile = profile_id(service, &params.profile.0)?;
    let done = call::<FramesClose>(service, &params).await?;
    let frames = params.frames;
    service
        .holdings
        .remove(&Holding::Frames { profile, frames });
    Ok(done)
}
