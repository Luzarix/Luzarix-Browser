//! `stream.stop`: ends the pump (its viewers are disconnected), closes the ring on the engine when it still runs,
//! and answers what was sent.

use std::sync::Arc;

use lb_api::common::selectors::ProfileSelector;
use lb_api::methods::frames::close::{FramesClose, FramesCloseParams};
use lb_api::methods::stream::stop::{StreamStop, StreamStopParams, StreamTotals};
use lb_server::MethodTable;

use crate::errors::{ApiResult, from_store};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<StreamStop, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

async fn handle(service: &Arc<Service>, params: StreamStopParams) -> ApiResult<StreamTotals> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    let entry = service.streams.remove(&id, &params.stream)?;
    let totals = entry.pump.stop();
    if let Ok(link) = service.runtime.link(&id) {
        let close = FramesCloseParams {
            profile: ProfileSelector(id.0.to_string()),
            frames: entry.frames.clone(),
        };
        let _ = link.call::<FramesClose>(&close).await;
    }
    Ok(StreamTotals {
        frames: totals.frames,
        bytes: totals.bytes,
    })
}
