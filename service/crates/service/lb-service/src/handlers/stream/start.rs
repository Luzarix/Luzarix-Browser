//! `stream.start`: opens a ring of the page on the engine (at the stream's rate and size), starts a pump on it and
//! answers the WebSocket URL of its viewers, or writes the Annex-B stream to a file.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::common::selectors::ProfileSelector;
use lb_api::methods::frames::open::{FramesHandle, FramesKind, FramesOpen, FramesOpenParams};
use lb_api::methods::stream::start::{
    StreamHandle, StreamStart, StreamStartParams, StreamTarget, VideoCodec,
};
use lb_encoder::{EncoderError, PumpSettings, StreamMessage, StreamPump};
use lb_engine_link::EngineLink;
use lb_profile_schema::ProfileId;
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, error, from_store, invalid};
use crate::runtime::streams::ViewerSink;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<StreamStart, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    _context: &CallContext,
    params: StreamStartParams,
) -> ApiResult<StreamHandle> {
    if params.codec != VideoCodec::H264 {
        return Err(error(ErrorKind::NotSupported, "only H.264 streams for now"));
    }
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    let link = service.runtime.link(&id)?;
    let file = target_file(&params.to)?;
    let ring = open_ring(&link, &id, &params).await?;
    let settings = PumpSettings {
        ring: ring.name.clone(),
        fps: u32::from(params.fps),
    };
    let (pump, viewers) = match start_pump(settings, file) {
        Ok(started) => started,
        Err(e) => {
            close_ring(&link, &id, &ring).await;
            return Err(error(ErrorKind::EngineUnavailable, e.to_string()));
        }
    };
    let websocket = viewers.is_some();
    let (stream, token) = service.streams.add(id, ring.frames, pump, viewers)?;
    let url = if websocket {
        let address = service.streams.listener().await?;
        Some(format!("ws://{address}/streams/{stream}?token={token}"))
    } else {
        None
    };
    Ok(StreamHandle { stream, url })
}

/// The file of a `file` target, created now.
fn target_file(to: &StreamTarget) -> ApiResult<Option<File>> {
    match to {
        StreamTarget::Websocket => Ok(None),
        StreamTarget::File(path) if !Path::new(&path.0).is_absolute() => {
            Err(invalid("to", "the file path must be absolute"))
        }
        StreamTarget::File(path) => File::create(&path.0)
            .map(Some)
            .map_err(|e| invalid("to", format!("cannot create the file: {e}"))),
    }
}

/// A pump writing `file`, or a paused one for WebSocket viewers.
fn start_pump(
    settings: PumpSettings,
    file: Option<File>,
) -> Result<(StreamPump, Option<ViewerSink>), EncoderError> {
    match file {
        Some(file) => Ok((StreamPump::start(settings, false, file_sink(file))?, None)),
        None => {
            let viewers = ViewerSink::new();
            let pump = StreamPump::start(settings, true, viewers.sink())?;
            Ok((pump, Some(viewers)))
        }
    }
}

async fn open_ring(
    link: &EngineLink,
    id: &ProfileId,
    params: &StreamStartParams,
) -> ApiResult<FramesHandle> {
    let open = FramesOpenParams {
        profile: ProfileSelector(id.0.to_string()),
        page: params.page.clone(),
        kind: FramesKind::Ring,
        max_fps: Some(params.fps),
        max_size: params.max_size,
    };
    link.call::<FramesOpen>(&open).await
}

async fn close_ring(link: &EngineLink, id: &ProfileId, ring: &FramesHandle) {
    let close = lb_api::methods::frames::close::FramesCloseParams {
        profile: ProfileSelector(id.0.to_string()),
        frames: ring.frames.clone(),
    };
    let _ = link
        .call::<lb_api::methods::frames::close::FramesClose>(&close)
        .await;
}

/// Writes the Annex-B elementary stream; a write error ends the stream.
fn file_sink(mut file: File) -> impl FnMut(StreamMessage) -> bool + Send + 'static {
    move |message| match message {
        StreamMessage::Config(_) => true,
        StreamMessage::Unit { unit, .. } => file.write_all(&unit.data).is_ok(),
    }
}
