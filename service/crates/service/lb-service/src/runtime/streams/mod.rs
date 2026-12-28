//! Video streams of pages (`docs/reference/frames.md`, "Video stream"): each one a pump of `lb-encoder` reading a ring the
//! engine opened, its messages sent to the viewers of a loopback WebSocket ([`viewers`]) or written to a file.
//! A WebSocket stream encodes only while somebody watches.

mod viewers;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use lb_api::ErrorKind;
use lb_api::methods::frames::open::FramesId;
use lb_encoder::{StreamMessage, StreamPump};
use lb_profile_schema::ProfileId;
use tokio::sync::broadcast;

use crate::errors::{ApiResult, error};

/// Messages a viewer may still be sent before it falls behind.
const BACKLOG: usize = 64;

/// A message for the viewers.
#[derive(Debug, Clone)]
pub(crate) enum Outgoing {
    /// The `config` text.
    Text(Arc<str>),
    /// A unit message; `key` when a decoder can start with it.
    Binary { bytes: Arc<[u8]>, key: bool },
}

impl Outgoing {
    fn from_message(message: &StreamMessage) -> Outgoing {
        match message {
            StreamMessage::Config(config) => Outgoing::Text(config.to_json().into()),
            StreamMessage::Unit { unit, .. } => Outgoing::Binary {
                bytes: message.to_bytes().into(),
                key: unit.key,
            },
        }
    }
}

/// One stream.
#[derive(Debug)]
pub(crate) struct StreamEntry {
    pub(crate) profile: ProfileId,
    /// The frame delivery the stream reads.
    pub(crate) frames: FramesId,
    pub(crate) pump: StreamPump,
    /// Secret of the WebSocket URL.
    token: String,
    /// The channel to the viewers, alive while the pump runs (`None` for a file).
    channel: Option<broadcast::WeakSender<Outgoing>>,
    /// The newest `config`, sent first to a viewer that joins.
    config: Arc<Mutex<Option<Arc<str>>>>,
    viewers: AtomicUsize,
}

impl StreamEntry {
    fn joined(&self) {
        if self.viewers.fetch_add(1, Ordering::AcqRel) == 0 {
            self.pump.set_paused(false);
        }
        self.pump.request_key_frame();
    }

    fn left(&self) {
        if self.viewers.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.pump.set_paused(true);
        }
    }
}

/// A sink for a WebSocket stream: its channel, its cached `config`, and the sink function for the pump.
pub(crate) struct ViewerSink {
    sender: broadcast::Sender<Outgoing>,
    config: Arc<Mutex<Option<Arc<str>>>>,
}

impl ViewerSink {
    /// A channel without viewers yet.
    pub(crate) fn new() -> ViewerSink {
        ViewerSink {
            sender: broadcast::channel(BACKLOG).0,
            config: Arc::default(),
        }
    }

    /// The pump's sink: every message goes to the viewers (none watching is fine).
    pub(crate) fn sink(&self) -> impl FnMut(StreamMessage) -> bool + Send + 'static {
        let (sender, config) = (self.sender.clone(), self.config.clone());
        move |message| {
            let outgoing = Outgoing::from_message(&message);
            if let (Outgoing::Text(text), Ok(mut cached)) = (&outgoing, config.lock()) {
                *cached = Some(text.clone());
            }
            let _ = sender.send(outgoing);
            true
        }
    }
}

/// The streams of the service and the WebSocket listener of their viewers.
#[derive(Debug, Default)]
pub(crate) struct Streams {
    entries: Arc<Mutex<HashMap<String, Arc<StreamEntry>>>>,
    listener: tokio::sync::Mutex<Option<SocketAddr>>,
}

impl Streams {
    /// Adds a stream; `viewers` is its WebSocket sink (none for a file). Returns its id and token.
    pub(crate) fn add(
        &self,
        profile: ProfileId,
        frames: FramesId,
        pump: StreamPump,
        viewers: Option<ViewerSink>,
    ) -> ApiResult<(String, String)> {
        let id = format!("st-{}", &uuid::Uuid::new_v4().simple().to_string()[..12]);
        let token = random_token()?;
        let entry = StreamEntry {
            profile,
            frames,
            pump,
            token: token.clone(),
            channel: viewers.as_ref().map(|v| v.sender.downgrade()),
            config: viewers.map(|v| v.config).unwrap_or_default(),
            viewers: AtomicUsize::new(0),
        };
        // The pump holds the only strong sender: once it ends, the viewers' channel closes.
        if let Ok(mut entries) = self.entries.lock() {
            entries.retain(|_, entry| !entry.pump.ended());
            entries.insert(id.clone(), Arc::new(entry));
        }
        Ok((id, token))
    }

    /// Removes stream `id` of `profile`.
    pub(crate) fn remove(&self, profile: &ProfileId, id: &str) -> ApiResult<Arc<StreamEntry>> {
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| error(ErrorKind::InternalError, "streams lock"))?;
        match entries.get(id) {
            Some(entry) if entry.profile == *profile => {}
            _ => {
                return Err(error(
                    ErrorKind::NotFound,
                    format!("no stream {id} of this profile"),
                ));
            }
        }
        entries
            .remove(id)
            .ok_or_else(|| error(ErrorKind::NotFound, format!("no stream {id}")))
    }

    /// The address of the viewers' listener, started on first use.
    pub(crate) async fn listener(&self) -> ApiResult<SocketAddr> {
        let mut listener = self.listener.lock().await;
        if let Some(address) = *listener {
            return Ok(address);
        }
        let address = viewers::listen(self.entries.clone())
            .await
            .map_err(|e| error(ErrorKind::Resource, format!("stream listener: {e}")))?;
        *listener = Some(address);
        Ok(address)
    }
}

/// A secret of a loopback URL.
pub(crate) fn random_token() -> ApiResult<String> {
    let mut bytes = [0u8; 24];
    getrandom::fill(&mut bytes).map_err(|e| error(ErrorKind::InternalError, e.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
